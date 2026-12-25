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
fn a_bad_command_line_shows_the_usage() {
    for args in [&["frobnicate"][..], &["watch", "--every", "0"], &["set"]] {
        let out = run(args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(String::from_utf8_lossy(&out.stderr).contains("usage: blinkengraphs"));
    }
}

#[test]
fn commands_for_a_background_app_say_there_is_none() {
    for word in ["start", "restart", "quit"] {
        let out = run(&[word]);
        assert_eq!(out.status.code(), Some(1), "{word}");
        assert!(String::from_utf8_lossy(&out.stderr).contains("no background app"));
    }
}
