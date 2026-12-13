use std::{
    fs,
    io::Write,
    path::PathBuf,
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

    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("example.ts"));
}

struct Project(PathBuf);

impl Project {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("onyxia-fmt-{}-{name}", std::process::id()));
        fs::create_dir_all(path.join("src")).unwrap();
        Self(path)
    }

    fn write(&self, path: &str, source: &str) {
        fs::write(self.0.join(path), source).unwrap();
    }

    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.0.join(path)).unwrap()
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_onyxia-fmt"))
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap()
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn writes_the_working_directory_by_default_and_respects_ignores() {
    let project = Project::new("directory");
    project.write(".gitignore", "ignored.ts\n");
    project.write("src/ignored.ts", "const ignored=1;");
    project.write("src/code.ts", "const code=1;");
    project.write("src/untouched.json", "{}");

    let output = project.run(&[]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(project.read("src/code.ts"), "const code = 1\n");
    assert_eq!(project.read("src/ignored.ts"), "const ignored=1;");
    assert_eq!(project.read("src/untouched.json"), "{}");
}

#[test]
fn checks_globs_and_lists_differences_without_writing() {
    let project = Project::new("check");
    project.write("src/code.ts", "const code=1;");
    project.write("src/excluded.ts", "const excluded=1;");

    let output = project.run(&["--list-different", "src/**/*.ts", "!src/excluded.ts"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let listed = String::from_utf8(output.stdout).unwrap().replace('\\', "/");
    assert_eq!(listed, "src/code.ts\n");

    let output = project.run(&["--check", "src/code.ts"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert_eq!(project.read("src/code.ts"), "const code=1;");

    let output = project.run(&["--write", "src/code.ts"]);
    assert!(output.status.success(), "{output:?}");
    let output = project.run(&["--check", "src/code.ts"]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(project.read("src/excluded.ts"), "const excluded=1;");
}

#[test]
fn uses_an_explicit_config_and_handles_empty_matches() {
    let project = Project::new("config");
    project.write("style.json", r#"{"semi":true}"#);
    project.write("src/code.ts", "const code=1");

    let output = project.run(&["-c", "style.json", "src"]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(project.read("src/code.ts"), "const code = 1;\n");
    assert_eq!(project.run(&["missing.ts"]).status.code(), Some(2));
    assert!(
        project
            .run(&["--no-error-on-unmatched-pattern", "missing.ts"])
            .status
            .success()
    );
}
