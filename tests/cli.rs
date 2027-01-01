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
    assert_eq!(
        stdout(&f.run(&["list"])),
        "[ ] 1: buy milk\n1 tasks, 0 done\n"
    );
}

#[test]
fn done_marks_the_task_and_persists() {
    let f = TempFile::new("done");
    f.run(&["add", "walk dog"]);
    assert!(f.run(&["done", "1"]).status.success());
    assert_eq!(
        stdout(&f.run(&["list"])),
        "[x] 1: walk dog\n1 tasks, 1 done\n"
    );
}

#[test]
fn rm_removes_the_task() {
    let f = TempFile::new("rm");
    f.run(&["add", "a"]);
    f.run(&["add", "b"]);
    assert!(f.run(&["rm", "1"]).status.success());
    assert_eq!(stdout(&f.run(&["list"])), "[ ] 2: b\n1 tasks, 0 done\n");
}

#[test]
fn clear_done_removes_completed_tasks_and_keeps_ids() {
    let f = TempFile::new("clear_done");
    f.run(&["add", "a"]);
    f.run(&["add", "b"]);
    f.run(&["add", "c"]);
    f.run(&["done", "1"]);
    f.run(&["done", "3"]);
    let out = f.run(&["clear-done"]);
    assert!(out.status.success());
    assert_eq!(stdout(&out), "removed 2 tasks\n");
    assert_eq!(stdout(&f.run(&["list"])), "[ ] 2: b\n1 tasks, 0 done\n");
}

#[test]
fn clear_done_with_no_completed_tasks_removes_zero() {
    let f = TempFile::new("clear_done_none");
    f.run(&["add", "a"]);
    let out = f.run(&["clear-done"]);
    assert!(out.status.success());
    assert_eq!(stdout(&out), "removed 0 tasks\n");
    assert_eq!(stdout(&f.run(&["list"])), "[ ] 1: a\n1 tasks, 0 done\n");
}

#[test]
fn usage_lists_clear_done() {
    let f = TempFile::new("usage_clear_done");
    let out = f.run(&[]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("clear-done"));
}

#[test]
fn empty_list_says_so() {
    let f = TempFile::new("empty");
    assert_eq!(stdout(&f.run(&["list"])), "no tasks\n");
}

#[test]
fn list_ends_with_a_summary_line() {
    let f = TempFile::new("summary");
    f.run(&["add", "a"]);
    f.run(&["add", "b"]);
    f.run(&["add", "c"]);
    f.run(&["done", "2"]);
    assert_eq!(
        stdout(&f.run(&["list"])),
        "[ ] 1: a\n[x] 2: b\n[ ] 3: c\n3 tasks, 1 done\n"
    );
}

#[test]
fn list_sort_due_ends_with_the_same_summary_line() {
    let f = TempFile::new("summary_sort");
    f.run(&["add", "a", "--due", "2027-01-01"]);
    f.run(&["add", "b"]);
    f.run(&["done", "1"]);
    let out = stdout(&f.run(&["list", "--sort", "due"]));
    assert_eq!(out.lines().last(), Some("2 tasks, 1 done"));
}

#[test]
fn empty_list_has_no_summary_line() {
    let f = TempFile::new("summary_empty");
    assert_eq!(stdout(&f.run(&["list"])), "no tasks\n");
    assert_eq!(stdout(&f.run(&["list", "--sort", "due"])), "no tasks\n");
}

#[test]
fn missing_task_is_an_error() {
    let f = TempFile::new("missing");
    let out = f.run(&["done", "9"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("no task with id 9"));
}

#[test]
fn non_numeric_task_id_is_a_clear_error() {
    let f = TempFile::new("non_numeric_id");
    let out = f.run(&["done", "abc"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&out.stderr).trim_end(),
        "error: 'abc' is not a task id (ids are numbers, see todo list)"
    );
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

#[test]
fn help_flags_print_usage_to_stdout_and_exit_0() {
    let f = TempFile::new("help");
    for flag in ["--help", "-h"] {
        let out = f.run(&[flag]);
        assert_eq!(out.status.code(), Some(0), "flag: {flag}");
        assert!(stdout(&out).starts_with("usage:"), "flag: {flag}");
        assert!(stdout(&out).contains("todo clear-done"), "flag: {flag}");
        assert!(out.stderr.is_empty(), "flag: {flag}");
    }
}

#[test]
fn help_subcommand_prints_same_text_as_help_flag_and_exits_0() {
    let f = TempFile::new("help_subcommand");
    let flag = f.run(&["--help"]);
    let out = f.run(&["help"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(stdout(&out), stdout(&flag));
    assert!(stdout(&out).contains("todo help"));
    assert!(out.stderr.is_empty());
}

#[test]
fn help_subcommand_with_extra_argument_is_bad_usage() {
    let f = TempFile::new("help_extra");
    let out = f.run(&["help", "extra"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    assert!(String::from_utf8_lossy(&out.stderr).contains("usage:"));
}

#[test]
fn version_flags_print_version_to_stdout_and_exit_0() {
    let f = TempFile::new("version");
    let expected = format!("todo {}\n", env!("CARGO_PKG_VERSION"));
    for flag in ["--version", "-V"] {
        let out = f.run(&[flag]);
        assert_eq!(out.status.code(), Some(0), "flag: {flag}");
        assert_eq!(stdout(&out), expected, "flag: {flag}");
        assert!(out.stderr.is_empty(), "flag: {flag}");
    }
}

#[test]
fn usage_mentions_version() {
    let f = TempFile::new("usage_version");
    let out = f.run(&[]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("todo --version"));
}

#[test]
fn bad_usage_still_goes_to_stderr_with_nothing_on_stdout() {
    let f = TempFile::new("usage_unchanged");
    for args in [&[][..], &["--helpp"], &["-h", "extra"]] {
        let out = f.run(args);
        assert_eq!(out.status.code(), Some(2), "args: {args:?}");
        assert!(out.stdout.is_empty(), "args: {args:?}");
        assert!(String::from_utf8_lossy(&out.stderr).contains("usage:"));
    }
}

#[test]
fn add_with_due_date_and_list_shows_it() {
    let f = TempFile::new("due");
    let out = f.run(&["add", "buy", "--due", "2027-01-15", "milk"]);
    assert!(out.status.success());
    assert_eq!(
        stdout(&f.run(&["list"])),
        "[ ] 1: buy milk (due 2027-01-15)\n1 tasks, 0 done\n"
    );
}

#[test]
fn due_flag_can_come_first_and_leap_day_works() {
    let f = TempFile::new("due_first");
    assert!(f
        .run(&["add", "--due", "2028-02-29", "party"])
        .status
        .success());
    assert_eq!(
        stdout(&f.run(&["list"])),
        "[ ] 1: party (due 2028-02-29)\n1 tasks, 0 done\n"
    );
}

#[test]
fn invalid_due_date_is_an_error_and_adds_nothing() {
    let f = TempFile::new("bad_due");
    let out = f.run(&["add", "buy milk", "--due", "2027-02-30"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("2027-02-30"));
    assert_eq!(stdout(&f.run(&["list"])), "no tasks\n");
}

#[test]
fn due_without_a_value_is_bad_usage() {
    let f = TempFile::new("due_missing");
    assert_eq!(f.run(&["add", "x", "--due"]).status.code(), Some(2));
}

#[test]
fn list_sort_due_orders_by_date_undated_last_ties_by_id() {
    let f = TempFile::new("sort_due");
    f.run(&["add", "none"]);
    f.run(&["add", "late", "--due", "2028-01-01"]);
    f.run(&["add", "early", "--due", "2027-01-01"]);
    f.run(&["add", "tie", "--due", "2027-01-01"]);
    assert_eq!(
        stdout(&f.run(&["list", "--sort", "due"])),
        "[ ] 3: early (due 2027-01-01)\n\
         [ ] 4: tie (due 2027-01-01)\n\
         [ ] 2: late (due 2028-01-01)\n\
         [ ] 1: none\n\
         4 tasks, 0 done\n"
    );
}

#[test]
fn plain_list_stays_in_id_order() {
    let f = TempFile::new("plain_order");
    f.run(&["add", "late", "--due", "2028-01-01"]);
    f.run(&["add", "early", "--due", "2027-01-01"]);
    assert_eq!(
        stdout(&f.run(&["list"])),
        "[ ] 1: late (due 2028-01-01)\n[ ] 2: early (due 2027-01-01)\n\
         2 tasks, 0 done\n"
    );
}

#[test]
fn unknown_sort_key_is_bad_usage_and_usage_mentions_sort_due() {
    let f = TempFile::new("bad_sort");
    for args in [&["list", "--sort", "foo"][..], &["list", "--sort"]] {
        let out = f.run(args);
        assert_eq!(out.status.code(), Some(2), "args: {args:?}");
        assert!(String::from_utf8_lossy(&out.stderr).contains("--sort due"));
    }
}

#[test]
fn old_task_files_still_load() {
    let f = TempFile::new("old_file");
    fs::write(&f.0, "1\t0\tbuy milk\n").unwrap();
    assert_eq!(
        stdout(&f.run(&["list"])),
        "[ ] 1: buy milk\n1 tasks, 0 done\n"
    );
}

#[test]
fn undo_reopens_a_done_task() {
    let f = TempFile::new("undo");
    f.run(&["add", "walk dog"]);
    f.run(&["done", "1"]);
    let out = f.run(&["undo", "1"]);
    assert!(out.status.success());
    assert_eq!(stdout(&out), "reopened task 1\n");
    assert_eq!(
        stdout(&f.run(&["list"])),
        "[ ] 1: walk dog\n1 tasks, 0 done\n"
    );
}

#[test]
fn undo_missing_task_is_an_error() {
    let f = TempFile::new("undo_missing");
    let out = f.run(&["undo", "9"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("no task with id 9"));
}

#[test]
fn undo_task_that_is_not_done_says_so_and_succeeds() {
    let f = TempFile::new("undo_not_done");
    f.run(&["add", "walk dog"]);
    let out = f.run(&["undo", "1"]);
    assert!(out.status.success());
    assert_eq!(stdout(&out), "task 1 is not done\n");
    assert_eq!(
        stdout(&f.run(&["list"])),
        "[ ] 1: walk dog\n1 tasks, 0 done\n"
    );
}

#[test]
fn usage_lists_undo() {
    let f = TempFile::new("usage_undo");
    let out = f.run(&[]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("todo undo <id>"));
}

#[test]
fn usage_descriptions_share_one_column_and_lines_fit_80_chars() {
    let f = TempFile::new("usage_alignment");
    let out = f.run(&[]);
    let text = String::from_utf8_lossy(&out.stderr).into_owned();
    let mut columns = Vec::new();
    for line in text.lines().filter(|l| l.starts_with("  todo ")) {
        assert!(line.chars().count() <= 80, "line too long: {line:?}");
        let body = &line[2..];
        let gap = body.find("  ").expect("no description gap");
        let spaces = body[gap..].len() - body[gap..].trim_start_matches(' ').len();
        columns.push((2 + gap + spaces, line));
    }
    assert!(
        columns.len() >= 6,
        "expected all command lines: {columns:?}"
    );
    let first = columns[0].0;
    for (col, line) in &columns {
        assert_eq!(*col, first, "misaligned description: {line:?}");
    }
}

#[test]
fn add_with_each_priority_and_list_shows_it() {
    let f = TempFile::new("prio");
    assert!(f.run(&["add", "a", "--priority", "high"]).status.success());
    assert!(f.run(&["add", "--priority", "low", "b"]).status.success());
    assert!(f
        .run(&["add", "c", "--priority", "normal"])
        .status
        .success());
    assert!(f.run(&["add", "d"]).status.success());
    assert_eq!(
        stdout(&f.run(&["list"])),
        "[ ] 1: a [high]\n[ ] 2: b [low]\n[ ] 3: c\n[ ] 4: d\n4 tasks, 0 done\n"
    );
}

#[test]
fn priority_combines_with_due_in_either_order() {
    let f = TempFile::new("prio_due");
    f.run(&[
        "add",
        "buy milk",
        "--due",
        "2027-01-15",
        "--priority",
        "high",
    ]);
    f.run(&["add", "--priority", "low", "--due", "2027-02-01", "walk"]);
    assert_eq!(
        stdout(&f.run(&["list"])),
        "[ ] 1: buy milk (due 2027-01-15) [high]\n\
         [ ] 2: walk (due 2027-02-01) [low]\n2 tasks, 0 done\n"
    );
}

#[test]
fn invalid_priority_is_an_error_and_adds_nothing() {
    let f = TempFile::new("bad_prio");
    let out = f.run(&["add", "x", "--priority", "urgent"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("urgent"));
    assert_eq!(stdout(&f.run(&["list"])), "no tasks\n");
}

#[test]
fn priority_without_value_or_given_twice_is_bad_usage() {
    let f = TempFile::new("prio_usage");
    for args in [
        &["add", "x", "--priority"][..],
        &["add", "x", "--priority", "low", "--priority", "high"],
    ] {
        assert_eq!(f.run(args).status.code(), Some(2), "args: {args:?}");
    }
    assert_eq!(stdout(&f.run(&["list"])), "no tasks\n");
}

#[test]
fn old_files_load_with_normal_priority_and_priorities_persist() {
    let f = TempFile::new("prio_old");
    fs::write(&f.0, "1\t0\ta\n2\t0\tb\t2027-01-15\n").unwrap();
    f.run(&["add", "c", "--priority", "high"]);
    assert_eq!(
        stdout(&f.run(&["list"])),
        "[ ] 1: a\n[ ] 2: b (due 2027-01-15)\n[ ] 3: c [high]\n3 tasks, 0 done\n"
    );
}

#[test]
fn usage_mentions_priority() {
    let f = TempFile::new("usage_prio");
    let out = f.run(&[]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("--priority"));
}
