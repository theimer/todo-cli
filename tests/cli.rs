//! End-to-end tests: run the real `todo` binary the way a user would.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

/// A task file in a fresh temp folder, deleted when the test ends.
struct TempFile(PathBuf);

impl TempFile {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("todo-test-{}-{name}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        TempFile(dir.join("todo.txt"))
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_todo"))
            .args(args)
            .env("TODO_FILE", &self.0)
            .output()
            .expect("failed to run todo")
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        if let Some(dir) = self.0.parent() {
            let _ = fs::remove_dir_all(dir);
        }
    }
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn add_then_list_shows_the_task() {
    let f = TempFile::new("add_list");
    let out = f.run(&["add", "buy", "milk"]);
    assert!(out.status.success());
    assert_eq!(stdout(&out), "added task 1\n");
    assert_eq!(stdout(&f.run(&["list"])), "[ ] 1: buy milk\n");
}

#[test]
fn done_marks_the_task_and_persists() {
    let f = TempFile::new("done");
    f.run(&["add", "walk dog"]);
    assert!(f.run(&["done", "1"]).status.success());
    assert_eq!(stdout(&f.run(&["list"])), "[x] 1: walk dog\n");
}

#[test]
fn rm_removes_the_task() {
    let f = TempFile::new("rm");
    f.run(&["add", "a"]);
    f.run(&["add", "b"]);
    assert!(f.run(&["rm", "1"]).status.success());
    assert_eq!(stdout(&f.run(&["list"])), "[ ] 2: b\n");
}

#[test]
fn empty_list_says_so() {
    let f = TempFile::new("empty");
    assert_eq!(stdout(&f.run(&["list"])), "no tasks\n");
}

#[test]
fn missing_task_is_an_error() {
    let f = TempFile::new("missing");
    let out = f.run(&["done", "9"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("no task with id 9"));
}

#[test]
fn bad_usage_prints_help_and_exits_2() {
    let f = TempFile::new("usage");
    for args in [&[][..], &["frobnicate"], &["add"], &["done"]] {
        let out = f.run(args);
        assert_eq!(out.status.code(), Some(2), "args: {args:?}");
        assert!(String::from_utf8_lossy(&out.stderr).contains("usage:"));
    }
}
