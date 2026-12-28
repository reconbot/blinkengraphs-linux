//! Runs the program: what it says it is, and what it refuses.
use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_blinkengraphs"))
        .args(args)
        .output()
        .unwrap()
}

/// `.cargo/config.toml` gives the shared crates the version, so it must match Cargo.toml's.
#[test]
fn it_names_this_package_s_version() {
    let out = run(&["version"]);
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        format!("blinkengraphs {}\n", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn a_mistake_is_told_from_an_answer() {
    for (args, says) in [
        (&["frobnicate"][..], "unknown command frobnicate"),
        (&["status"], "use `check`"),
        (&["domain"], "domain needs a target"),
    ] {
        let out = run(args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(out.stdout.is_empty());
        assert!(String::from_utf8_lossy(&out.stderr).contains(says));
    }
    let help = run(&[]);
    assert!(help.status.success() && help.stderr.is_empty());
}
