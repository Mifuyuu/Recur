//! End-to-end tests for external Rust crates declared in `native/Cargo.toml`.
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

fn temp_dir(tag: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let d = std::env::temp_dir().join(format!(
        "recur-cli-native-crates-{}-{}-{tag}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn builds_app_with_local_crate_in_native_cargo_toml() {
    let root = temp_dir("e2e");
    let app = root.join("app");
    let helper = root.join("คลัง/ตัวช่วย");
    std::fs::create_dir_all(app.join("src")).unwrap();
    std::fs::create_dir_all(app.join("native")).unwrap();
    std::fs::create_dir_all(helper.join("src")).unwrap();

    // Local external Rust crate referenced via relative path from native/Cargo.toml.
    std::fs::write(
        helper.join("Cargo.toml"),
        "[package]\nname = \"math_helper\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .unwrap();
    std::fs::write(
        helper.join("src/lib.rs"),
        "pub fn double_sum(a: f64, b: f64) -> f64 {\n    assert!(a >= 0.0);\n    (a + b) * 2.0\n}\n",
    )
    .unwrap();

    std::fs::write(
        app.join("recur.json"),
        "{\n  \"title\": \"NativeCrateApp\",\n  \"width\": 400,\n  \"height\": 300,\n  \"permissions\": [\"command:math.double\"]\n}\n",
    )
    .unwrap();
    std::fs::write(
        app.join("src/App.tsx"),
        r#"import { command, startTask, useState } from "recur";

export const doubleSum = command<{ a: number; b: number }, { total: number }>("math.double");

export default function App() {
  const [total, setTotal] = useState(0);
  return (
    <div>
      <button onClick={() => startTask(doubleSum, { a: 3, b: 4 }, { onDone: (r) => setTotal(r.total), onError: () => {} })}>
        Go {total}
      </button>
    </div>
  );
}
"#,
    )
    .unwrap();
    std::fs::write(
        app.join("native/Cargo.toml"),
        "[dependencies]\nmath_helper = { path = \"../../คลัง/ตัวช่วย\" }\n",
    )
    .unwrap();
    std::fs::write(
        app.join("native/mod.rs"),
        r#"use super::commands::*;

pub fn math_double(input: MathDoubleInput, _job: &Job<MathDoubleEvent>) -> Result<MathDoubleOutput, Failure> {
    Ok(MathDoubleOutput { total: math_helper::double_sum(input.a, input.b) })
}
"#,
    )
    .unwrap();

    let recur = env!("CARGO_BIN_EXE_recur");
    let check = Command::new(recur).args(["check"]).arg(&app).output().unwrap();
    assert!(
        check.status.success(),
        "recur check failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&check.stdout),
        String::from_utf8_lossy(&check.stderr)
    );

    let out_bin = root.join("native-crate-app");
    let build = || {
        let build = Command::new(recur)
            .args(["build", "--debug", "--out"])
            .arg(&out_bin)
            .arg(&app)
            .env("CARGO_NET_OFFLINE", "true")
            .output()
            .unwrap();
        assert!(
            build.status.success(),
            "recur build failed:\nstdout: {}\nstderr: {}",
            String::from_utf8_lossy(&build.stdout),
            String::from_utf8_lossy(&build.stderr)
        );
        std::fs::read_to_string(app.join("native/Cargo.lock")).unwrap().replace("\r\n", "\n")
    };
    let versions = build();
    assert!(out_bin.is_file(), "expected built binary at {}", out_bin.display());

    // The program says where a mistake in the crate is, but not in which folder of this computer.
    let text = String::from_utf8_lossy(&std::fs::read(&out_bin).unwrap()).replace('\\', "/");
    assert!(text.contains("ตัวช่วย/src/lib.rs"));
    assert!(!text.contains("คลัง/ตัวช่วย"));

    // Everything but the crate itself has the version that Recur was tested with, and nothing names this one build.
    let recur_lock = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Cargo.lock")).unwrap().replace("\r\n", "\n");
    let new: Vec<&str> = versions.split("\n\n").skip(1).map(|p| p.split("\nsource").next().unwrap().split("\ndependencies").next().unwrap().trim()).filter(|p| !recur_lock.contains(p)).collect();
    assert_eq!(new, ["[[package]]\nname = \"math_helper\"\nversion = \"0.1.0\""]);

    // They stay when nothing else of the build is left.
    assert!(Command::new(recur).arg("clean").arg(&app).output().unwrap().status.success());
    assert_eq!(build(), versions);

    let _ = std::fs::remove_dir_all(&root);
}
