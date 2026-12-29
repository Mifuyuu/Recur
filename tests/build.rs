//! Compiles every example and test app with the Recur compiler, so tests run the real output.
use std::path::Path;

fn main() {
    let out = std::env::var("OUT_DIR").unwrap();
    let mut index = String::new();
    let mut folders = String::new();
    for group in ["../examples", "apps"] {
        println!("cargo:rerun-if-changed={group}");
        for e in std::fs::read_dir(group).unwrap() {
            let dir = e.unwrap().path();
            if !dir.join("recur.json").exists() {
                continue;
            }
            let name = dir.file_name().unwrap().to_string_lossy().to_string();
            match recur_compiler::compile(&dir) {
                Ok(o) => {
                    let file = Path::new(&out).join(format!("{name}.rs"));
                    std::fs::write(&file, o.code).unwrap();
                    folders += &format!("(&{name}::APP, {:?}), ", std::path::absolute(&dir).unwrap().display().to_string());
                    index += &format!("#[allow(warnings)]\n#[path = {:?}]\npub mod {name};\n", file.display().to_string());
                }
                Err(f) => {
                    for d in f.diags {
                        let src = std::fs::read_to_string(&d.file).unwrap_or_default();
                        eprintln!("{}", d.render(&src, Path::new(".")));
                    }
                    panic!("{name} does not compile");
                }
            }
        }
    }
    index += &format!("/// Where the source of each app is.\npub static FOLDERS: &[(&recur_runtime::App, &str)] = &[{folders}];\n");
    std::fs::write(Path::new(&out).join("apps.rs"), index).unwrap();
}
