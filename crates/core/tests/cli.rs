use std::{
    io::Write,
    process::{Command, Output, Stdio},
};

fn format(path: &str, source: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_onyxia-fmt"))
        .args(["--stdin-filepath", path])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(source).unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn formats_stdin_using_a_virtual_path() {
    let output = format("virtual/example.ts", b"const answer=42;\n");

    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"const answer = 42\n");
    assert!(output.stderr.is_empty(), "{output:?}");
}

#[test]
fn reports_a_formatting_error_without_writing_source_to_stdout() {
    let output = format("virtual/example.ts", b"const = ;\n");

    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("example.ts"));
}

#[test]
fn rejects_missing_arguments() {
    let output = Command::new(env!("CARGO_BIN_EXE_onyxia-fmt"))
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("--stdin-filepath"));
}
