use std::env;
use std::fs;
use std::io::ErrorKind;
use std::process::ExitCode;

use todo::{Priority, Task, TodoList};

const USAGE: &str = "usage:
  todo add <title...> [--due YYYY-MM-DD]   add a task
      [--priority low|normal|high]         (default: normal)
  todo list [--sort due]                   show tasks (sort due: earliest first)
  todo done <id>                           mark a task done
  todo undo <id>                           reopen a task marked done
  todo rm <id>                             remove a task
  todo clear-done                          remove all completed tasks
  todo help                                show this help (same as --help)
  todo --version                           show the version

Tasks are saved to the file in $TODO_FILE, or ./todo.txt if it isn't set.";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() == 1 && (args[0] == "--help" || args[0] == "-h" || args[0] == "help") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    if args.len() == 1 && (args[0] == "--version" || args[0] == "-V") {
        println!("todo {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(Failure::Usage) => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
        Err(Failure::Error(msg)) => {
            eprintln!("error: {msg}");
            ExitCode::from(1)
        }
    }
}

enum Failure {
    Usage,
    Error(String),
}

impl<E: std::error::Error> From<E> for Failure {
    fn from(e: E) -> Self {
        Failure::Error(e.to_string())
    }
}

fn run(args: &[String]) -> Result<(), Failure> {
    let path = env::var("TODO_FILE").unwrap_or_else(|_| "todo.txt".to_string());
    let mut list = match fs::read_to_string(&path) {
        Ok(text) => TodoList::from_text(&text)?,
        Err(e) if e.kind() == ErrorKind::NotFound => TodoList::new(),
        Err(e) => return Err(e.into()),
    };

    match args.first().map(String::as_str) {
        Some("add") if args.len() > 1 => {
            let mut words = Vec::new();
            let mut due: Option<&str> = None;
            let mut priority: Option<&str> = None;
            let mut rest = args[1..].iter();
            while let Some(a) = rest.next() {
                if a == "--due" {
                    match rest.next() {
                        Some(d) if due.is_none() => due = Some(d),
                        _ => return Err(Failure::Usage),
                    }
                } else if a == "--priority" {
                    match rest.next() {
                        Some(p) if priority.is_none() => priority = Some(p),
                        _ => return Err(Failure::Usage),
                    }
                } else {
                    words.push(a.as_str());
                }
            }
            let priority: Priority = priority.map(str::parse).transpose()?.unwrap_or_default();
            let id = list.add_full(&words.join(" "), due, priority)?;
            fs::write(&path, list.to_text())?;
            println!("added task {id}");
        }
        Some("list") if args.len() == 1 || (args.len() == 3 && args[1] == "--sort") => {
            let tasks: Vec<&Task> = match args.get(2).map(String::as_str) {
                None => list.tasks().iter().collect(),
                Some("due") => list.sorted_by_due(),
                Some(_) => return Err(Failure::Usage),
            };
            if tasks.is_empty() {
                println!("no tasks");
                return Ok(());
            }
            for t in tasks {
                let mark = if t.done { "x" } else { " " };
                let due = t
                    .due
                    .as_ref()
                    .map_or(String::new(), |d| format!(" (due {d})"));
                let prio = match t.priority {
                    Priority::Normal => String::new(),
                    p => format!(" [{}]", p.as_str()),
                };
                println!("[{mark}] {}: {}{due}{prio}", t.id, t.title);
            }
            let (total, done) = list.counts();
            println!("{total} tasks, {done} done");
        }
        Some("clear-done") if args.len() == 1 => {
            let n = list.clear_done();
            fs::write(&path, list.to_text())?;
            println!("removed {n} tasks");
        }
        Some(cmd @ ("done" | "rm" | "undo")) if args.len() == 2 => {
            let id: usize = args[1].parse().map_err(|_| {
                Failure::Error(format!(
                    "'{}' is not a task id (ids are numbers, see todo list)",
                    args[1]
                ))
            })?;
            if cmd == "done" {
                list.complete(id)?;
                println!("completed task {id}");
            } else if cmd == "undo" {
                if list.reopen(id)? {
                    println!("reopened task {id}");
                } else {
                    println!("task {id} is not done");
                    return Ok(());
                }
            } else {
                list.remove(id)?;
                println!("removed task {id}");
            }
            fs::write(&path, list.to_text())?;
        }
        _ => return Err(Failure::Usage),
    }
    Ok(())
}
