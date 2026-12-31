//! `recur new | dev | check | build | run | clean | doctor | installer | key | update`
mod doctor;
mod installer;
mod pe;
mod resource;
mod update;

use recur_compiler::diag::{Diag, Level};
use recur_compiler::{full_path, native_deps};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{exit, Command, Stdio};

const HELP: &str = concat!("Recur v", env!("CARGO_PKG_VERSION"), ": write the screen in React-style TSX and CSS, and get a native program

Commands
  recur new    <folder>     create a new app
  recur dev    [folder]     open the app and follow every change you save (needs no Rust)
  recur check  [folder]     only check the code, without a build
  recur build  [folder]     build a program into dist/ in the app folder
  recur run    [folder]     build, then open it
  recur clean  [folder]     remove .recur/ and the program in dist/, but not installers
  recur doctor [folder]     check Rust, Recur runtime files, and the app
  recur installer [folder]
                            make a Windows installer in dist/
  recur key <file>          create the secret key that signs updates
  recur update [folder] --key <key file>
                            make an installer and a signed update file, see docs/UPDATE.md
  recur version             show which version of Recur this is (also -v and --version)

  [folder] defaults to the current folder (.) when omitted.

Options of update
  --key <file>         the secret key, can be given more than once while changing keys
                       or set the variable RECUR_KEY
  --notes \"<text>\"     tell people what is new in this version
  --setup <file>       use an installer that is already made and signed

Options of build, run, installer, update and doctor
  --painter cpu|gpu    what draws the screen (cpu is the default and uses less memory)
  --target <triple>    build (or check with doctor) for another system, such as x86_64-pc-windows-gnu
  --out <file>         where to put the program
  --debug              builds faster, but the program is larger and slower (not for installer and update)
  --sign \"<command>\"   sign Windows programs with this command, {file} is the file to sign
                       or set the variable RECUR_SIGN, see docs/INSTALLER.md");

fn fail(m: impl std::fmt::Display) -> ! {
    eprintln!("error: {m}");
    exit(1)
}

fn print(diags: &[Diag], base: &Path) {
    let base = full_path(base).unwrap_or(base.to_path_buf());
    for d in diags {
        let source = std::fs::read_to_string(&d.file).unwrap_or_default();
        eprintln!("{}", d.render(source.trim_start_matches('\u{feff}'), &base));
    }
}

struct Options {
    dir: PathBuf,
    painter: String,
    target: Option<String>,
    out: Option<PathBuf>,
    debug: bool,
    /// Command that signs a Windows program, with `{file}` in it.
    sign: Option<String>,
}

impl Options {
    fn windows(&self) -> bool {
        self.target.as_ref().map_or(cfg!(windows), |t| t.contains("windows"))
    }
}

fn main() {
    // The window that asks for a file is a second run of this program.
    recur_native::dialog::serve();
    recur_live::serve();
    let mut args = std::env::args().skip(1);
    let command = args.next().unwrap_or_default();
    if matches!(command.as_str(), "" | "help" | "-h" | "--help") {
        return println!("{HELP}");
    }
    if matches!(command.as_str(), "version" | "-v" | "-V" | "--version") {
        return println!(concat!("recur ", env!("CARGO_PKG_VERSION")));
    }
    if !matches!(command.as_str(), "new" | "key" | "update" | "dev" | "check" | "build" | "installer" | "run" | "clean" | "doctor") {
        fail(format!("Unknown command {command}\n\n{HELP}"));
    }
    let mut o = Options { dir: PathBuf::new(), painter: "cpu".into(), target: None, out: None, debug: false, sign: std::env::var("RECUR_SIGN").ok().filter(|s| !s.trim().is_empty()) };
    let (mut keys, mut notes, mut ready) = (Vec::new(), String::new(), None);
    while let Some(a) = args.next() {
        let mut value = |n: &str| args.next().unwrap_or_else(|| fail(format!("{n} needs a value after it")));
        match a.as_str() {
            "-h" | "--help" => return println!("{HELP}"),
            "--painter" => o.painter = value("--painter"),
            "--target" => o.target = Some(value("--target")),
            "--out" => o.out = Some(value("--out").into()),
            "--key" if command == "update" => keys.push(value("--key").into()),
            "--notes" if command == "update" => notes = value("--notes"),
            "--setup" if command == "update" => ready = Some(value("--setup").into()),
            "--debug" => o.debug = true,
            "--sign" => o.sign = Some(value("--sign")),
            x if x.starts_with('-') => fail(format!("Unknown option {x} (see them all with recur help)")),
            x if o.dir.as_os_str().is_empty() => o.dir = x.into(),
            x => fail(format!("Unexpected value: {x}")),
        }
    }
    let explicit_dir = !o.dir.as_os_str().is_empty();
    if !explicit_dir {
        match command.as_str() {
            "new" => fail("Say where to create the app, such as recur new my-app"),
            "key" => fail("Say where to keep the key too, such as recur key C:\\keys\\my-app.key"),
            _ => o.dir = PathBuf::from("."),
        }
    }
    if !matches!(o.painter.as_str(), "cpu" | "gpu") {
        fail("--painter can be cpu or gpu");
    }
    match command.as_str() {
        "new" => new(&o.dir),
        "key" => update::key(&o.dir),
        "update" => update::make(o, keys, notes, ready),
        "dev" => dev(&o.dir),
        "check" => {
            compile(&o.dir);
            println!("No problems found");
        }
        "build" => println!("Done: {}", build(&o).display()),
        "clean" => clean(&o),
        "doctor" => doctor::run(&o.dir, explicit_dir, o.target.as_deref()),
        "installer" => {
            let made = installer::make(o);
            println!("Done: {} ({:.1} MB)", made.file.display(), made.size as f64 / 1048576.0);
            if !made.signed {
                println!("This file is not signed. Windows will warn whoever opens it, and some computers will not open it at all. How to sign it is in docs/INSTALLER.md");
            }
        }
        "run" => {
            let exe = build(&o);
            let s = Command::new(&exe).status().unwrap_or_else(|e| fail(format!("Cannot open {}: {e}", exe.display())));
            exit(s.code().unwrap_or(1));
        }
        _ => unreachable!(),
    }
}

fn clean(o: &Options) {
    if !o.dir.is_dir() {
        fail(format!("Cannot find the folder {}", o.dir.display()));
    }
    if !o.dir.join("recur.json").exists() {
        fail(format!("Cannot find recur.json in {}", o.dir.display()));
    }
    let name = app_name(&o.dir);
    let mut targets = vec![o.dir.join(".recur")];
    if std::env::var_os("RECUR_BUILD_DIR").is_some() {
        let external = work_folder(o, &name);
        // The variable may name a folder of apps, and then this is the source of one.
        if external.join("recur.json").exists() || full_path(&external).is_some_and(|e| full_path(&o.dir).unwrap().starts_with(e)) {
            fail(format!("{} is an app, not a build folder, so nothing was removed. Set RECUR_BUILD_DIR to a folder of its own", external.display()));
        }
        // Only a build writes this line. Anything else there belongs to somebody.
        if std::fs::read_to_string(external.join("Cargo.toml")).is_ok_and(|t| t.contains("recur-runtime/painter-cpu")) {
            targets.push(external);
        }
    }
    let mut removed = 0usize;
    for path in targets {
        if path.exists() {
            std::fs::remove_dir_all(&path).unwrap_or_else(|e| fail(format!("Cannot remove {}: {e}", path.display())));
            println!("Removed {}", path.display());
            removed += 1;
        }
    }
    // Installers may be signed or sent to people already, and the rest was put there by somebody.
    let dist = o.dir.join("dist");
    for path in [dist.join(&name), dist.join(format!("{name}.exe"))] {
        if path.is_file() {
            std::fs::remove_file(&path).unwrap_or_else(|e| fail(format!("Cannot remove {}: {e}", path.display())));
            println!("Removed {}", path.display());
            removed += 1;
        }
    }
    // Works only when nothing is left in it.
    let _ = std::fs::remove_dir(&dist);
    if removed == 0 {
        println!("Nothing to clean");
    }
    if dist.is_dir() {
        println!("Kept the other files in {}", dist.display());
    }
}

fn dev(dir: &Path) {
    if !dir.is_dir() {
        fail(format!("Cannot find the folder {}", dir.display()));
    }
    // What the main thread has, less some room for the system. See build.rs for Windows.
    recur_live::STACK.store(if cfg!(windows) { 48 << 20 } else { 6 << 20 }, std::sync::atomic::Ordering::Relaxed);
    let _ = recur_live::watch::dev(dir, print);
}

fn compile(dir: &Path) -> recur_compiler::Output {
    match recur_compiler::compile(dir) {
        Ok(o) => {
            print(&o.warnings, dir);
            o
        }
        Err(f) => {
            print(&f.diags, dir);
            let n = f.diags.iter().filter(|d| d.level == Level::Error).count();
            fail(format!("Problems to fix: {n}"))
        }
    }
}

fn app_name(dir: &Path) -> String {
    let full = full_path(dir).unwrap_or(dir.to_path_buf());
    let n = full.file_name().map_or("app".into(), |n| n.to_string_lossy().to_string());
    let clean: String = n.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' }).collect();
    if clean.starts_with(|c: char| c.is_ascii_alphabetic()) { clean } else { format!("app-{clean}") }
}

/// Writes only when needed, so that Cargo does not rebuild for nothing.
fn write(path: &Path, text: &str) {
    if std::fs::read_to_string(path).map_or(true, |old| old != text) {
        std::fs::write(path, text).unwrap_or_else(|e| fail(format!("Cannot write {}: {e}", path.display())));
    }
}

/// The code of Recur: where `RECUR_HOME` says, or next to this program as in a release, or where it was built.
fn home() -> PathBuf {
    let beside = || std::env::current_exe().ok()?.parent().filter(|d| d.join("crates/recur-runtime").is_dir()).map(PathBuf::from);
    std::env::var_os("RECUR_HOME").map(PathBuf::from).or_else(beside).unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
}

/// A crate that is part of Recur, as a path that fits into a Cargo.toml.
fn part(name: &str) -> String {
    let p = full_path(&home().join("crates").join(name)).unwrap_or_else(|| fail(format!("Cannot find {name}. Set RECUR_HOME to the folder of Recur")));
    p.display().to_string().replace('\\', "/")
}

/// Where the files of a build go. `RECUR_BUILD_DIR` keeps them away from the app folder.
fn work_folder(o: &Options, name: &str) -> PathBuf {
    match std::env::var_os("RECUR_BUILD_DIR") {
        Some(d) => PathBuf::from(d).join(name),
        None => full_path(&o.dir).unwrap().join(".recur"),
    }
}

/// Cargo tells packages apart by their name only when each is a workspace of its own. Two apps that share
/// a target folder and a name would otherwise get each other's old parts.
fn package(name: &str, work: &Path) -> String {
    let mut h = std::hash::DefaultHasher::new();
    std::hash::Hash::hash(&full_path(work), &mut h);
    format!("{name}-{:08x}", std::hash::Hasher::finish(&h) as u32)
}

/// One program that Cargo makes.
struct Program<'a> {
    /// Folder with its Cargo.toml.
    from: &'a Path,
    name: &'a str,
    features: &'a str,
    /// Where Cargo keeps what it made, inside the usual folder.
    group: &'a str,
    /// Where the app keeps the versions of its own crates, if it has any.
    lock: Option<&'a Path>,
    /// Crates that cannot have the version they had before.
    free: &'a [&'a str],
    /// The app's crates that are on this computer.
    crates: &'a [PathBuf],
    /// Icon, version and manifest, for Windows.
    resources: Option<&'a resource::Resources>,
    /// What went wrong if Cargo says so.
    blame: &'a dyn Fn(&str) -> &'static str,
    /// Their Rust code may be in folders outside of the app.
    packages: &'a [recur_compiler::packages::Package],
}

/// Runs Cargo. Returns the finished file, where Cargo put it.
fn cargo(o: &Options, p: &Program) -> PathBuf {
    // The same dependency versions that Recur itself was tested with. Always all of them, because Cargo takes
    // out what an app does not use yet.
    let lock = p.from.join("Cargo.lock");
    let recur = std::fs::read_to_string(home().join("Cargo.lock")).unwrap_or_else(|e| fail(format!("Cannot read the Cargo.lock of Recur: {e}. Set RECUR_HOME to the folder of Recur")));
    let mut versions = match p.lock.filter(|l| l.exists()) {
        Some(own) => {
            let r = std::fs::read_to_string(own).map_err(|e| e.to_string()).and_then(|own| native_deps::lock(&recur, &own).map_err(|e| e.to_string()));
            r.unwrap_or_else(|e| fail(format!("Cannot read {}. Restore an older copy of it, or remove it to choose the versions of the crates again\n{e}", own.display())))
        }
        None => recur,
    };
    versions = p.free.iter().fold(versions, |v, name| without(&v, name));
    write(&lock, &versions);
    let target_dir = std::env::var_os("CARGO_TARGET_DIR").map_or(work_folder(o, &app_name(&o.dir)).join("target"), PathBuf::from).join(p.group);
    let _ = std::fs::create_dir_all(&target_dir);
    let target_dir = full_path(&target_dir).unwrap_or(target_dir);
    let mut c = Command::new(std::env::var_os("CARGO").unwrap_or("cargo".into()));
    c.arg("rustc").arg("--manifest-path").arg(p.from.join("Cargo.toml")).args(["--bin", p.name]).env("CARGO_TARGET_DIR", &target_dir);
    if !p.features.is_empty() {
        c.args(["--features", p.features]);
    }
    if !o.debug {
        c.arg("--release");
    }
    if let Some(t) = &o.target {
        c.args(["--target", t]);
    }
    // Programs made with Microsoft's tools otherwise need a library that many computers do not have.
    c.args(["--config", "target.'cfg(target_env = \"msvc\")'.rustflags = [\"-Ctarget-feature=+crt-static\"]"]);
    // Rust writes the places of its source files into the program. Short names there keep the folders of
    // this computer, and with them the name of its user, out of what others get.
    // shortcut: Cargo skips these when RUSTFLAGS is set, use CARGO_ENCODED_RUSTFLAGS if people build that way.
    let own = |var: &str, folder: &str| std::env::var_os(var).map(PathBuf::from).or_else(|| Some(std::env::home_dir()?.join(folder)));
    let short = |from: PathBuf, to: &str| format!("--remap-path-prefix={}={to}", full_path(&from).unwrap_or(from).display());
    let mut folders = vec![(own("RUSTUP_HOME", ".rustup"), "rustup"), (own("CARGO_HOME", ".cargo"), "cargo"), (Some(home()), "recur"), (Some(target_dir.clone()), "build")];
    if !p.crates.is_empty() {
        // shortcut: folders that only these crates name keep their full path outside the home folder, ask cargo metadata if that matters.
        folders.insert(0, (std::env::home_dir(), "home"));
        folders.extend(p.crates.iter().map(|c| (Some(c.clone()), c.file_name().and_then(|n| n.to_str()).unwrap_or("crate"))));
    }
    let flags: Vec<String> = folders.into_iter().filter_map(|(from, to)| Some(format!("\"{}\"", short(from?, to).replace('\\', "\\\\").replace('"', "\\\"")))).collect();
    c.arg("--config").arg(format!("target.'cfg(all())'.rustflags = [{}]", flags.join(", ")));
    // Only for the app itself: apps that share a target folder also share the parts made with the flags above.
    c.arg("--").arg(short(o.dir.clone(), "app")).args(p.packages.iter().map(|p| short(p.dir.clone(), &p.name)));
    if let Some(r) = p.resources {
        let msvc = o.target.as_ref().map_or(cfg!(target_env = "msvc"), |t| t.contains("msvc"));
        let bytes = if msvc { r.res() } else { r.object() };
        // Named after its contents, because Cargo only looks at the name.
        let mut h = std::hash::DefaultHasher::new();
        std::hash::Hash::hash(&bytes, &mut h);
        let file = target_dir.join(format!("{}-{:016x}.{}", p.name, std::hash::Hasher::finish(&h), if msvc { "res" } else { "o" }));
        write_bytes(&file, &bytes);
        c.arg(format!("-Clink-arg={}", file.display()));
    }
    c.stdout(Stdio::null()).stderr(Stdio::piped());
    let mut child = c.spawn().unwrap_or_else(|e| fail(format!("Cannot run cargo: {e}. Install Rust from https://rustup.rs first")));
    let mut text = String::new();
    let mut conflict = String::new();
    if let Some(stderr) = child.stderr.take() {
        let mut reader = BufReader::new(stderr);
        let mut buf = Vec::new();
        while reader.read_until(b'\n', &mut buf).unwrap_or(0) > 0 {
            let line = String::from_utf8_lossy(&buf);
            if p.lock.is_some() && (!conflict.is_empty() || line.contains("failed to select a version for `")) {
                conflict.push_str(&line);
            } else {
                eprint!("{line}");
            }
            text.push_str(&line);
            buf.clear();
        }
    }
    let status = child.wait().unwrap_or_else(|e| fail(format!("Cannot wait for cargo: {e}")));
    if !status.success() {
        // A crate of the app needs another version of something than Recur does. Cargo stays with the lock file even then.
        if let Some(name) = conflict.split('`').nth(1).filter(|name| without(&versions, name) != versions) {
            eprintln!("Taking another version of {name}, because the crates in native/Cargo.toml need it");
            return cargo(o, &Program { free: &[p.free, &[name]].concat(), ..*p });
        }
        eprint!("{conflict}");
        if let (Some(t), true) = (&o.target, text.contains("target may not be installed")) {
            fail(format!("Rust on this computer cannot build for {t} yet. Add it with: rustup target add {t}"));
        }
        if text.contains("linker `") && text.contains("not found") {
            fail("Cannot find the linker for the target system. To make Windows programs on Linux, install mingw-w64 (Ubuntu: gcc-mingw-w64-x86-64)");
        }
        fail((p.blame)(&text));
    }
    if let Some(own) = p.lock {
        let made = std::fs::read_to_string(&lock).unwrap_or_else(|e| fail(format!("Cannot read {}: {e}", lock.display())));
        // Without the program itself, whose name is different on every computer.
        write(own, &without(&made, &package(p.name, p.from)));
    }
    let mut made = target_dir;
    if let Some(t) = &o.target {
        made = made.join(t);
    }
    made.join(if o.debug { "debug" } else { "release" }).join(if o.windows() { format!("{}.exe", p.name) } else { p.name.into() })
}

/// A lock file without one crate.
fn without(lock: &str, name: &str) -> String {
    let name = format!("name = \"{name}\"");
    lock.split("\n[[package]]").filter(|p| !p.lines().any(|l| l == name)).collect::<Vec<_>>().join("\n[[package]]")
}

fn write_bytes(path: &Path, bytes: &[u8]) {
    if std::fs::read(path).map_or(true, |old| old != bytes) {
        std::fs::write(path, bytes).unwrap_or_else(|e| fail(format!("Cannot write {}: {e}", path.display())));
    }
}

fn build(o: &Options) -> PathBuf {
    let name = app_name(&o.dir);
    let app = compile(&o.dir);
    if app.config.encrypt_files && !o.windows() {
        fail("encryptFiles works only in programs for Windows so far. Take it out of recur.json to build for this system. Files are then saved without encryption");
    }
    let made = program(o, &app, &name);
    let file = if o.windows() { format!("{name}.exe") } else { name };
    let out = place(&made, o.out.clone().unwrap_or_else(|| o.dir.join("dist").join(&file)));
    if let (true, Some(s)) = (o.windows(), &o.sign) {
        installer::sign(s, &out);
    }
    out
}

fn place(made: &Path, out: PathBuf) -> PathBuf {
    if let Some(p) = out.parent() {
        let _ = std::fs::create_dir_all(p);
    }
    std::fs::copy(made, &out).unwrap_or_else(|e| fail(format!("Cannot copy to {}: {e}", out.display())));
    full_path(&out).unwrap_or(out)
}

/// Makes the app itself. Returns the file, where Cargo put it.
fn program(o: &Options, out: &recur_compiler::Output, name: &str) -> PathBuf {
    if o.painter == "gpu" && out.needs_cpu {
        fail("--painter gpu cannot draw shadows (box-shadow), opacity, gradients, svg or images from outside the app yet. Build with the cpu painter, which is the default");
    }
    if o.painter == "gpu" && out.pictures > 0 {
        fail("--painter gpu cannot draw images yet. Build with the cpu painter, which is the default");
    }
    let work = work_folder(o, name);
    std::fs::create_dir_all(work.join("src")).unwrap_or_else(|e| fail(format!("Cannot create {}: {e}", work.display())));
    let runtime = part("recur-runtime");
    let reader = if out.config.screen_reader { ", \"screen-reader\"" } else { "" };
    let network: String = [(out.network, ", \"network\""), (out.outside, ", \"pictures\""), (out.update, ", \"update\"")].iter().filter(|f| f.0).map(|f| f.1).collect();
    // A mistake in the app's own Rust code should end that command, not the app. Being able to do that
    // makes the program larger, so only apps with such code pay for it.
    let panic = if out.commands { "unwind" } else { "abort" };
    write(
        &work.join("Cargo.toml"),
        &format!(
            "[package]\nname = \"{}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[[bin]]\nname = \"{name}\"\npath = \"src/main.rs\"\n\n[workspace]\n\n[features]\ncpu = [\"recur-runtime/painter-cpu\"]\ngpu = [\"recur-runtime/painter-gpu\"]\n\n\
             [dependencies]\nrecur-runtime = {{ path = \"{runtime}\", default-features = false, features = [\"window\"{reader}{network}] }}\n{}\n\
             [profile.release]\nopt-level = \"s\"\nlto = \"fat\"\ncodegen-units = 1\npanic = \"{panic}\"\nstrip = true\n",
            package(name, &work), out.native_deps.toml
        ),
    );
    write(&work.join("src/app.rs"), &out.code);
    write(&work.join("src/main.rs"), "#![cfg_attr(not(debug_assertions), windows_subsystem = \"windows\")]\n#[allow(warnings)]\nmod app;\nfn main() {\n    recur_runtime::run(&app::APP)\n}\n");

    // Checked on every system, so that a picture that does not work is not found out on Windows only.
    let about = resource::About { title: &out.config.title, publisher: &out.config.publisher, version: &out.config.version, file: &format!("{name}.exe"), dialogs: false };
    let resources = resource::Resources::new(out.config.icon.as_deref(), &about).unwrap_or_else(|e| fail(e));
    let known = o.target.as_ref().map_or(cfg!(target_arch = "x86_64"), |t| t.starts_with("x86_64"));
    eprintln!("Building {name} (the first time takes longer than the next ones)");
    let commands = out.commands;
    let crates = !out.native_deps.toml.is_empty();
    let lock = o.dir.join("native").join("Cargo.lock");
    cargo(
        o,
        &Program {
            packages: &out.config.packages,
            from: &work,
            name,
            features: &o.painter,
            group: &o.painter,
            lock: crates.then_some(lock.as_path()),
            free: &[],
            crates: &out.native_deps.folders,
            resources: (o.windows() && known).then_some(&resources),
            blame: &|text| {
                if crates && ["failed to select a version", "no matching package", "failed to parse manifest", "failed to get `", "failed to download"].iter().any(|t| text.contains(t)) {
                    "Cargo could not get the crates in native/Cargo.toml. See the lines above, and check their names, versions and folders. New crates also need the internet once"
                } else if crates && text.contains("failed to run custom build command") {
                    "A crate in native/Cargo.toml, or one that it uses, could not be built. See the lines above"
                } else if commands && text.lines().any(|l| l.trim_start().starts_with("-->") && l.replace('\\', "/").contains("native/")) {
                    "The build failed. The app's own Rust code (the native folder) has something to fix. See the lines above that start with -->"
                } else {
                    "The build failed. If the text above mentions src/app.rs, this is a bug in the Recur compiler, not in your code"
                }
            },
        },
    )
}

fn new(dir: &Path) {
    if dir.exists() && std::fs::read_dir(dir).map_or(true, |mut d| d.next().is_some()) {
        fail(format!("{} already has files in it", dir.display()));
    }
    let _ = std::fs::create_dir_all(dir.join("src"));
    let name = app_name(dir);
    write(&dir.join("recur.json"), &format!("{{\n  \"title\": \"{name}\",\n  \"width\": 480,\n  \"height\": 360\n}}\n"));
    write(&dir.join(".gitignore"), ".recur/\ndist/\n");
    // Only for editors, which then know what "recur" offers and what each value is.
    write(&dir.join("tsconfig.json"), include_str!("new/tsconfig.json"));
    write(&dir.join("recur.d.ts"), include_str!("new/recur.d.ts"));
    write(
        &dir.join("src/App.tsx"),
        "import { useState } from \"recur\";\nimport \"./app.css\";\n\nexport default function App() {\n  const [count, setCount] = useState(0);\n\n  return (\n    <div className=\"app\">\n      <h1>Hello</h1>\n      <button className=\"button\" onClick={() => setCount(count + 1)}>\n        Clicked {count} times\n      </button>\n    </div>\n  );\n}\n",
    );
    write(
        &dir.join("src/app.css"),
        "body {\n  margin: 0;\n}\n\n.app {\n  display: flex;\n  flex-direction: column;\n  align-items: center;\n  justify-content: center;\n  gap: 12px;\n  height: 100vh;\n}\n\n.button {\n  padding: 10px 18px;\n  border: none;\n  border-radius: 8px;\n  background: #2563eb;\n  color: white;\n  font-size: 16px;\n  cursor: pointer;\n}\n\n.button:hover {\n  background: #1d4ed8;\n}\n",
    );
    println!("Created. Open it with: recur dev {}", dir.display());
}
