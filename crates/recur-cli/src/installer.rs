//! `recur installer`: the app, packed into one setup program for Windows.
//!
//! Order matters for signatures. The app and the uninstaller are signed first and packed after that, so
//! that what ends up on the computer is signed too, and the setup program is signed last.
use crate::resource::{About, Resources};
use crate::{app_name, cargo, compile, fail, package, part, pe, place, program, work_folder, write, write_bytes, Options, Program};
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct Made {
    pub file: PathBuf,
    pub size: usize,
    pub signed: bool,
}

/// Folders in %LOCALAPPDATA% that belong to Windows or to others. The app's data would land in them.
const NOT_AN_ID: [&str; 6] = ["programs", "microsoft", "packages", "temp", "google", "history"];

pub fn make(mut o: Options) -> Made {
    if !o.windows() {
        if o.target.is_some() {
            fail("Installers can only be made for Windows");
        }
        o.target = Some("x86_64-pc-windows-gnu".into());
    }
    if !o.target.as_ref().map_or(cfg!(target_arch = "x86_64"), |t| t.starts_with("x86_64")) {
        fail("Installers can only be made for Windows on x64 (Windows on ARM can probably run x64 programs, but this has not been tried)");
    }
    if o.debug {
        fail("--debug cannot be used with installer, because the program would be large and open a black window");
    }
    let out = compile(&o.dir);
    let c = &out.config;
    let missing: Vec<&str> = [("id", c.id.is_empty()), ("version", c.version.is_empty())].iter().filter(|m| m.1).map(|m| m.0).collect();
    if !missing.is_empty() {
        fail(format!("An installer needs {} in recur.json, such as \"id\": \"com.example.notes\", \"version\": \"1.0.0\"", missing.join(" and ")));
    }
    if NOT_AN_ID.contains(&c.id.as_str()) {
        fail(format!("The id \"{}\" cannot be used for an installer, because it is the name of a folder that belongs to Windows or another program", c.id));
    }
    if c.publisher.is_empty() {
        eprintln!("warning: there is no publisher in recur.json, so the installer will say that the publisher is not given");
    }

    let name = app_name(&o.dir);
    let exe = format!("{name}.exe");
    if exe.eq_ignore_ascii_case(recur_installer::UNINSTALLER) {
        fail("The app folder cannot be named uninstall, because the uninstaller has that name");
    }
    let work = work_folder(&o, &name).join("installer");
    let pack = work.join("pack");
    for d in [&pack, &work.join("src/bin")] {
        std::fs::create_dir_all(d).unwrap_or_else(|e| fail(format!("Cannot create {}: {e}", d.display())));
    }

    // Cargo's own copies stay unsigned, so that it does not see a change and build again.
    let app = place(&program(&o, &out, &name), pack.join(&exe));
    check(&app);
    finish(&o, &app);

    write(
        &work.join("Cargo.toml"),
        &format!(
            "[package]\nname = \"{}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[lib]\nname = \"recur_setup\"\n\n[workspace]\n\n[dependencies]\nrecur-installer = {{ path = \"{}\" }}\n\n\
             [profile.release]\nopt-level = \"s\"\nlto = \"fat\"\ncodegen-units = 1\npanic = \"abort\"\nstrip = true\n",
            package("recur-setup", &work),
            part("recur-installer")
        ),
    );
    write(
        &work.join("src/lib.rs"),
        &format!("pub static APP: recur_installer::Product = recur_installer::Product {{ id: {:?}, name: {:?}, exe: {exe:?}, version: {:?}, publisher: {:?} }};\n", c.id, c.title, c.version, c.publisher),
    );
    write(&work.join("src/bin/uninstall.rs"), "#![windows_subsystem = \"windows\"]\nfn main() {\n    std::process::exit(recur_installer::uninstall(&recur_setup::APP))\n}\n");
    let make = |bin: &str, title: &str| {
        let about = About { title, publisher: &c.publisher, version: &c.version, file: &format!("{bin}.exe"), dialogs: true };
        let r = Resources::new(c.icon.as_deref(), &about).unwrap_or_else(|e| fail(e));
        eprintln!("Making {bin}.exe");
        cargo(&o, &Program { from: &work, name: bin, features: "", group: "installer", lock: None, free: &[], crates: &[], packages: &[], resources: Some(&r), blame: &|_| "The installer could not be made. This is a bug in Recur, not in your code" })
    };

    let uninstaller = place(&make("uninstall", &format!("Uninstall {}", c.title)), pack.join(recur_installer::UNINSTALLER));
    finish(&o, &uninstaller);

    let (a, u) = (squeeze(&app), squeeze(&uninstaller));
    write_bytes(&pack.join("app.xz"), &a.1);
    write_bytes(&pack.join("uninstall.xz"), &u.1);
    write(
        &work.join("src/bin/setup.rs"),
        &format!(
            "#![windows_subsystem = \"windows\"]\nuse recur_installer::Packed;\nstatic FILE: Packed = Packed {{ data: include_bytes!(\"../../pack/app.xz\"), size: {} }};\nstatic UNINSTALLER: Packed = Packed {{ data: include_bytes!(\"../../pack/uninstall.xz\"), size: {} }};\n\
             fn main() {{\n    std::process::exit(recur_installer::setup(&recur_setup::APP, &FILE, &UNINSTALLER))\n}}\n",
            a.0, u.0
        ),
    );
    let setup = place(&make("setup", &format!("{} setup", c.title)), o.out.clone().unwrap_or_else(|| o.dir.join("dist").join(format!("{name}-{}-setup.exe", c.version))));
    finish(&o, &setup);
    let bytes = std::fs::read(&setup).unwrap_or_default();
    Made { size: bytes.len(), signed: pe::signed(&bytes), file: setup }
}

fn finish(o: &Options, file: &Path) {
    if let Some(s) = &o.sign {
        sign(s, file);
    }
}

/// A program that only starts on the computer that made it is of no use to anyone else.
fn check(exe: &Path) {
    let bytes = std::fs::read(exe).unwrap_or_default();
    match pe::foreign(&bytes) {
        Some(f) if f.is_empty() => {}
        Some(f) => fail(format!("The app needs {}, which many computers do not have, so an installer cannot be made for it. If RUSTFLAGS is set, remove it and try again", f.join(", "))),
        None => fail(format!("{} is not a 64-bit Windows program", exe.display())),
    }
}

/// Size before, and the file packed.
fn squeeze(file: &Path) -> (usize, Vec<u8>) {
    use lzma_rust2::{CheckType, XzOptions, XzWriter};
    use std::io::Write;
    let bytes = std::fs::read(file).unwrap_or_else(|e| fail(format!("Cannot read {}: {e}", file.display())));
    let mut o = XzOptions::with_preset(9);
    o.set_check_sum_type(CheckType::Crc32);
    // Programs pack better when jumps to the same place look the same.
    o.prepend_pre_filter(lzma_rust2::FilterType::BcjX86, 0);
    let packed = XzWriter::new(Vec::new(), o).and_then(|mut w| {
        w.write_all(&bytes)?;
        w.finish()
    });
    (bytes.len(), packed.unwrap_or_else(|e| fail(format!("Cannot compress {}: {e}", file.display()))))
}

/// Splits a command at its spaces. Double quotes keep words together; there is no shell in between.
fn words(command: &str) -> Vec<String> {
    let (mut all, mut word, mut quoted, mut any) = (Vec::new(), String::new(), false, false);
    for c in command.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                any = true;
            }
            c if c.is_whitespace() && !quoted => {
                if any || !word.is_empty() {
                    all.push(std::mem::take(&mut word));
                }
                any = false;
            }
            c => word.push(c),
        }
    }
    if any || !word.is_empty() {
        all.push(word);
    }
    all
}

/// Runs the person's own command on a file, and makes sure that it did sign it.
pub fn sign(command: &str, file: &Path) {
    let all = words(command);
    if all.is_empty() || !all.iter().skip(1).any(|w| w.contains("{file}")) {
        fail("The signing command needs {file} where the name of the file goes, such as --sign \"signtool sign /fd SHA256 {file}\"");
    }
    let shown = file.file_name().unwrap_or_default().to_string_lossy().to_string();
    eprintln!("Signing {shown}");
    // The command itself is not shown anywhere: it may hold a password.
    let r = Command::new(&all[0]).args(all[1..].iter().map(|w| w.replace("{file}", &file.display().to_string()))).output();
    let r = r.unwrap_or_else(|e| fail(format!("Cannot run {}: {e}", all[0])));
    if !r.status.success() {
        eprintln!("{}{}", String::from_utf8_lossy(&r.stdout), String::from_utf8_lossy(&r.stderr));
        fail(format!("{shown} could not be signed. See what the signing program says above"));
    }
    if !pe::signed(&std::fs::read(file).unwrap_or_default()) {
        fail(format!("The signing command ended without an error, but {shown} still has no signature"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands() {
        assert_eq!(words(r#"signtool  sign /n "My Name" {file}"#), ["signtool", "sign", "/n", "My Name", "{file}"]);
        assert_eq!(words(r#""C:\Program Files\x\sign.exe" "" a"b c"d"#), [r"C:\Program Files\x\sign.exe", "", "ab cd"]);
        assert!(words("  ").is_empty());
    }

    #[test]
    fn unpacks_what_it_packed() {
        let f = std::env::temp_dir().join(format!("recur-squeeze-{}", std::process::id()));
        // Something like a program: calls to one place from many, and a long run of nothing.
        let mut bytes: Vec<u8> = (0..60_000u32).flat_map(|i| [0xE8].into_iter().chain((900_000 - i * 5).to_le_bytes())).collect();
        bytes.extend([0; 5000]);
        std::fs::write(&f, &bytes).unwrap();
        let (size, packed) = squeeze(&f);
        std::fs::remove_file(&f).unwrap();
        assert!(packed.len() < 3000, "{}", packed.len());
        let unpack = |data: Vec<u8>, size| recur_installer::Packed { data: data.leak(), size }.unpack();
        assert!(unpack(packed.clone(), size) == Some(bytes));
        assert!(unpack(packed.clone(), size - 1).is_none());
        assert!(unpack(packed.clone(), size + 1).is_none());
        // One bad byte anywhere is noticed.
        for at in (0..packed.len()).step_by(packed.len() / 40) {
            let mut bad = packed.clone();
            bad[at] ^= 0x10;
            assert!(unpack(bad, size).is_none(), "byte {at}");
        }
        assert!(unpack(packed[..packed.len() / 2].to_vec(), size).is_none());
    }
}
