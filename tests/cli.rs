//! Runs the built `muga` binary and checks what a person at a shell sees.

use std::process::{Command, Output};

fn muga(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_muga"))
        .args(args)
        .output()
        .expect("the muga binary starts")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn version_goes_to_standard_output_with_status_0() {
    let output = muga(&["--version"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        text(&output.stdout),
        format!("muga {}\n", env!("CARGO_PKG_VERSION"))
    );
    assert_eq!(text(&output.stderr), "");
}

#[test]
fn help_lists_the_four_commands() {
    let output = muga(&["--help"]);
    assert_eq!(output.status.code(), Some(0));
    let usage = text(&output.stdout);
    for command in ["run", "check", "test", "fmt"] {
        assert!(usage.contains(&format!("\n  {command} ")), "{command}");
    }
}

#[test]
fn a_command_that_is_not_implemented_exits_with_status_2() {
    let output = muga(&["test", "tool.muga"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(text(&output.stdout), "");
    assert_eq!(
        text(&output.stderr),
        "muga: `test` is not implemented yet\n"
    );
}

#[test]
fn an_unknown_command_exits_with_status_2() {
    let output = muga(&["build"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(text(&output.stdout), "");
    assert!(text(&output.stderr).starts_with("muga: unknown command `build`\n"));
}

#[test]
fn no_command_exits_with_status_2() {
    let output = muga(&[]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(text(&output.stdout), "");
    assert!(text(&output.stderr).starts_with("muga: no command given\n"));
}
