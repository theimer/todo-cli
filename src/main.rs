use std::env;
use std::fs;
use std::io::ErrorKind;
use std::process::ExitCode;

use todo::TodoList;

const USAGE: &str = "usage:
  todo add <title...>   add a task
  todo list             show all tasks
  todo done <id>        mark a task done
  todo rm <id>          remove a task

Tasks are saved to the file in $TODO_FILE, or ./todo.txt if it isn't set.";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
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
            let id = list.add(&args[1..].join(" "))?;
            fs::write(&path, list.to_text())?;
            println!("added task {id}");
        }
        Some("list") if args.len() == 1 => {
            if list.tasks().is_empty() {
                println!("no tasks");
            }
            for t in list.tasks() {
                let mark = if t.done { "x" } else { " " };
                println!("[{mark}] {}: {}", t.id, t.title);
            }
        }
        Some(cmd @ ("done" | "rm")) if args.len() == 2 => {
            let id: usize = args[1]
                .parse()
                .map_err(|_| Failure::Error(format!("'{}' is not a task id", args[1])))?;
            if cmd == "done" {
                list.complete(id)?;
                println!("completed task {id}");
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
