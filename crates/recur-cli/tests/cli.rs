//! Integration tests for the `recur` CLI commands (`new`, `check`, `clean`, `doctor`, default `.`).
use std::path::{Path, PathBuf};
use std::process::Command;

struct TempDir(PathBuf);

impl TempDir {
    fn new(label: &str) -> Self {
        let mut p = std::env::temp_dir();
        let pid = std::process::id();
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        p.push(format!("recur-cli-test-{label}-{pid}-{nanos}"));
        std::fs::create_dir_all(&p).unwrap();
        Self(p)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn recur() -> Command {
    Command::new(env!("CARGO_BIN_EXE_recur"))
}

#[test]
fn version_help_and_unknown_command() {
    let ver = recur().arg("--version").output().unwrap();
    assert!(ver.status.success());
    let stdout = String::from_utf8_lossy(&ver.stdout);
    assert!(stdout.starts_with("recur "), "unexpected version output: {stdout}");

    let help = recur().args(["check", "--help"]).output().unwrap();
    assert!(help.status.success());
    let help_out = String::from_utf8_lossy(&help.stdout);
    assert!(help_out.contains("recur clean"));
    assert!(help_out.contains("recur doctor"));

    let bad = recur().arg("nonexistent-subcommand").output().unwrap();
    assert!(!bad.status.success());
    let stderr = String::from_utf8_lossy(&bad.stderr);
    assert!(stderr.contains("Unknown command nonexistent-subcommand"), "stderr: {stderr}");

    let new_missing = recur().arg("new").output().unwrap();
    assert!(!new_missing.status.success());
    assert!(String::from_utf8_lossy(&new_missing.stderr).contains("recur new"));
}

#[test]
fn new_check_clean_and_default_current_folder() {
    let tmp = TempDir::new("ergonomics");
    let app = tmp.path().join("demo");

    let created = recur().args(["new", app.to_str().unwrap()]).output().unwrap();
    assert!(created.status.success(), "stderr: {}", String::from_utf8_lossy(&created.stderr));

    // Running `recur check` with no folder argument defaults to `.`.
    let checked = recur().arg("check").current_dir(&app).output().unwrap();
    assert!(checked.status.success(), "stderr: {}", String::from_utf8_lossy(&checked.stderr));
    assert!(String::from_utf8_lossy(&checked.stdout).contains("No problems found"));

    // Running `recur clean` with nothing to clean.
    let nothing = recur().arg("clean").current_dir(&app).output().unwrap();
    assert!(nothing.status.success());
    assert!(String::from_utf8_lossy(&nothing.stdout).contains("Nothing to clean"));

    // Create dummy `.recur` and `dist` directories and verify `recur clean` removes both.
    std::fs::create_dir_all(app.join(".recur/src")).unwrap();
    std::fs::write(app.join(".recur/src/main.rs"), "fn main() {}").unwrap();
    std::fs::create_dir_all(app.join("dist")).unwrap();
    std::fs::write(app.join("dist/demo"), "bin").unwrap();

    let cleaned = recur().arg("clean").current_dir(&app).output().unwrap();
    assert!(cleaned.status.success(), "stderr: {}", String::from_utf8_lossy(&cleaned.stderr));
    let clean_out = String::from_utf8_lossy(&cleaned.stdout);
    assert!(clean_out.contains("Removed"), "stdout: {clean_out}");
    assert!(!app.join(".recur").exists());
    assert!(!app.join("dist").exists());

    // What a build cannot make again, or did not make, stays.
    std::fs::create_dir_all(app.join("dist")).unwrap();
    for f in ["demo", "demo.exe", "demo-1.0.0-setup.exe", "notes.txt"] {
        std::fs::write(app.join("dist").join(f), "x").unwrap();
    }
    let cleaned = recur().arg("clean").current_dir(&app).output().unwrap();
    assert!(String::from_utf8_lossy(&cleaned.stdout).contains("Kept the other files"));
    let mut left: Vec<_> = std::fs::read_dir(app.join("dist")).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).collect();
    left.sort();
    assert_eq!(left, ["demo-1.0.0-setup.exe", "notes.txt"]);

    // Safety guard: `recur clean` refuses to delete `dist/` in a non-Recur folder.
    let unrelated = tmp.path().join("not-recur");
    std::fs::create_dir_all(unrelated.join("dist")).unwrap();
    let refused = recur().arg("clean").current_dir(&unrelated).output().unwrap();
    assert!(!refused.status.success());
    assert!(unrelated.join("dist").exists());
}

#[test]
fn clean_never_removes_the_source_of_an_app() {
    let tmp = TempDir::new("clean-source");
    let app = tmp.path().join("demo");
    assert!(recur().args(["new", app.to_str().unwrap()]).status().unwrap().success());
    let clean = |builds: &Path| recur().arg("clean").current_dir(&app).env("RECUR_BUILD_DIR", builds).output().unwrap();

    // The builds are kept in the folder that has the apps: demo is the app itself.
    std::fs::create_dir_all(app.join("dist")).unwrap();
    let out = clean(tmp.path());
    assert!(!out.status.success() && String::from_utf8_lossy(&out.stderr).contains("is an app"));
    assert!(app.join("src/App.tsx").exists() && app.join("dist").exists());

    // Something else that has the same name stays, and what a build made goes.
    let builds = tmp.path().join("builds");
    std::fs::create_dir_all(builds.join("demo")).unwrap();
    std::fs::write(builds.join("demo/Cargo.toml"), "[package]\nname = \"mine\"\n").unwrap();
    assert!(clean(&builds).status.success());
    assert!(builds.join("demo").exists());
    std::fs::write(builds.join("demo/Cargo.toml"), "cpu = [\"recur-runtime/painter-cpu\"]\n").unwrap();
    assert!(clean(&builds).status.success());
    assert!(!builds.join("demo").exists() && app.join("src/App.tsx").exists());
}

#[test]
fn doctor_checks_environment_and_app() {
    let tmp = TempDir::new("doctor");

    // In a folder without recur.json, `recur doctor` checks environment only and succeeds.
    let env_only = recur().arg("doctor").current_dir(tmp.path()).output().unwrap();
    assert!(
        env_only.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&env_only.stdout),
        String::from_utf8_lossy(&env_only.stderr)
    );
    let env_out = String::from_utf8_lossy(&env_only.stdout);
    assert!(env_out.contains("Doctor: all checks passed"), "stdout: {env_out}");

    // On a newly created valid app, `recur doctor` inside the app folder passes.
    let app = tmp.path().join("healthy");
    assert!(recur().args(["new", app.to_str().unwrap()]).status().unwrap().success());
    let healthy = recur().arg("doctor").current_dir(&app).output().unwrap();
    assert!(
        healthy.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&healthy.stdout),
        String::from_utf8_lossy(&healthy.stderr)
    );
    let healthy_out = String::from_utf8_lossy(&healthy.stdout);
    assert!(healthy_out.contains("compiles cleanly"), "stdout: {healthy_out}");
    assert!(healthy_out.contains("Doctor: all checks passed"), "stdout: {healthy_out}");

    // Breaking the app causes `recur doctor <folder>` to report a failure and exit non-zero.
    std::fs::write(app.join("src/App.tsx"), "export default function App() { return <div>{oops}</div>; }\n").unwrap();
    let broken = recur().args(["doctor", app.to_str().unwrap()]).output().unwrap();
    assert!(!broken.status.success());
    let broken_err = String::from_utf8_lossy(&broken.stderr);
    assert!(broken_err.contains("App failed to compile"), "stderr: {broken_err}");
}
