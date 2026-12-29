//! `recur dev` runs apps step by step, which needs more stack than a built program. Windows gives the main
//! thread only 1 MB unless the program asks for more. It takes memory only when it is used.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let msvc = std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
        println!("cargo:rustc-link-arg-bins={}", if msvc { "/STACK:67108864" } else { "-Wl,--stack,67108864" });
    }
}
