//! A finished program says nothing about the computer that made it.
use std::path::{Path, PathBuf};
use std::process::Command;

#[test]
fn programs_do_not_name_the_folders_they_were_made_from() {
    let root = std::fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")).unwrap();
    let root = PathBuf::from(root.to_str().unwrap().trim_start_matches(r"\\?\"));
    let work = std::env::temp_dir().join(format!("recur-paths-{}", std::process::id()));
    let app = work.join("my app");
    // An app with Rust code of its own, in a folder with a space in its name.
    for f in ["recur.json", "src/App.tsx", "src/app.css", "src/commands.ts", "native/mod.rs"] {
        std::fs::create_dir_all(app.join(f).parent().unwrap()).unwrap();
        std::fs::copy(root.join("examples/primes").join(f), app.join(f)).unwrap();
    }
    let code = std::fs::read_to_string(app.join("native/mod.rs")).unwrap();
    std::fs::write(app.join("native/mod.rs"), format!("{code}\n#[used]\nstatic HERE: &str = file!();\n")).unwrap();
    let made = work.join("made");
    // Quick to make, and with less left out than usual.
    let out = Command::new(env!("CARGO_BIN_EXE_recur"))
        .arg("build").arg(&app).arg("--out").arg(&made)
        .envs([("CARGO_PROFILE_RELEASE_LTO", "off"), ("CARGO_PROFILE_RELEASE_OPT_LEVEL", "0"), ("CARGO_PROFILE_RELEASE_CODEGEN_UNITS", "16")])
        .env_remove("CARGO_TARGET_DIR").env_remove("RUSTFLAGS").env_remove("CARGO_ENCODED_RUSTFLAGS")
        .output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let bytes = std::fs::read(&made).unwrap();
    let _ = std::fs::remove_dir_all(&work);

    // Both kinds of slashes, and texts of Windows with two bytes a letter.
    let text = |b: Vec<u8>| String::from_utf8_lossy(&b).to_lowercase().replace('\\', "/");
    let all = [text(bytes.clone()), text(bytes.iter().copied().step_by(2).collect()), text(bytes.iter().copied().skip(1).step_by(2).collect())];
    let user = std::env::home_dir().unwrap();
    for secret in [user.as_path(), &root, &work] {
        let s = secret.display().to_string().to_lowercase().replace('\\', "/");
        for t in &all {
            if let Some(i) = t.find(&s) {
                panic!("the program names {s}: {:?}", t[i..].chars().take(120).collect::<String>());
            }
        }
    }
    assert!(all[0].contains("app/native/mod.rs"), "the places in the code are still there, by their short names");
}
