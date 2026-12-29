//! The usual ways to ask for the version.
use std::process::Command;

#[test]
fn every_way_to_ask_gives_the_version() {
    for ask in ["version", "-v", "-V", "--version"] {
        let out = Command::new(env!("CARGO_BIN_EXE_recur")).arg(ask).output().unwrap();
        assert!(out.status.success(), "{ask}");
        assert_eq!(String::from_utf8(out.stdout).unwrap().trim_end(), concat!("recur ", env!("CARGO_PKG_VERSION")), "{ask}");
    }
}
