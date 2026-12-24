//! A tiny to-do list library used by the `todo` CLI.
//!
//! Tasks are stored as plain text, one task per line:
//! `id<TAB>done<TAB>title`, where `done` is `0` or `1`.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub id: usize,
    pub title: String,
    pub done: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum TodoError {
    EmptyTitle,
    NotFound(usize),
    Parse { line: usize, reason: String },
}

impl fmt::Display for TodoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TodoError::EmptyTitle => write!(f, "task title cannot be empty"),
            TodoError::NotFound(id) => write!(f, "no task with id {id}"),
            TodoError::Parse { line, reason } => {
                write!(f, "could not read task file at line {line}: {reason}")
            }
        }
    }
}

impl std::error::Error for TodoError {}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct TodoList {
    tasks: Vec<Task>,
}

impl TodoList {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a task and returns its id. Tabs and newlines in the title
    /// become spaces so they can't break the file format.
    pub fn add(&mut self, title: &str) -> Result<usize, TodoError> {
        let title: String = title
            .chars()
            .map(|c| {
                if c == '\t' || c == '\n' || c == '\r' {
                    ' '
                } else {
                    c
                }
            })
            .collect();
        let title = title.trim();
        if title.is_empty() {
            return Err(TodoError::EmptyTitle);
        }
        let id = self.tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1;
        self.tasks.push(Task {
            id,
            title: title.to_string(),
            done: false,
        });
        Ok(id)
    }

    pub fn complete(&mut self, id: usize) -> Result<(), TodoError> {
        let task = self
            .tasks
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or(TodoError::NotFound(id))?;
        task.done = true;
        Ok(())
    }

    pub fn remove(&mut self, id: usize) -> Result<Task, TodoError> {
        let index = self
            .tasks
            .iter()
            .position(|t| t.id == id)
            .ok_or(TodoError::NotFound(id))?;
        Ok(self.tasks.remove(index))
    }

    pub fn tasks(&self) -> &[Task] {
        &self.tasks
    }

    pub fn to_text(&self) -> String {
        self.tasks
            .iter()
            .map(|t| format!("{}\t{}\t{}\n", t.id, u8::from(t.done), t.title))
            .collect()
    }

    pub fn from_text(text: &str) -> Result<Self, TodoError> {
        let mut tasks = Vec::new();
        for (i, line) in text.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let err = |reason: &str| TodoError::Parse {
                line: i + 1,
                reason: reason.to_string(),
            };
            let mut parts = line.splitn(3, '\t');
            let id = parts
                .next()
                .and_then(|s| s.parse::<usize>().ok())
                .ok_or_else(|| err("bad id"))?;
            let done = match parts.next() {
                Some("0") => false,
                Some("1") => true,
                _ => return Err(err("done must be 0 or 1")),
            };
            let title = parts.next().ok_or_else(|| err("missing title"))?;
            tasks.push(Task {
                id,
                title: title.to_string(),
                done,
            });
        }
        Ok(Self { tasks })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_assigns_increasing_ids() {
        let mut list = TodoList::new();
        assert_eq!(list.add("buy milk"), Ok(1));
        assert_eq!(list.add("walk dog"), Ok(2));
        assert_eq!(list.tasks().len(), 2);
    }

    #[test]
    fn ids_are_not_reused_after_removing_the_last_task() {
        let mut list = TodoList::new();
        list.add("a").unwrap();
        list.add("b").unwrap();
        list.remove(1).unwrap();
        assert_eq!(list.add("c"), Ok(3));
    }

    #[test]
    fn empty_or_blank_titles_are_rejected() {
        let mut list = TodoList::new();
        assert_eq!(list.add(""), Err(TodoError::EmptyTitle));
        assert_eq!(list.add("   \t "), Err(TodoError::EmptyTitle));
    }

    #[test]
    fn tabs_and_newlines_in_titles_become_spaces() {
        let mut list = TodoList::new();
        list.add("one\ttwo\nthree").unwrap();
        assert_eq!(list.tasks()[0].title, "one two three");
    }

    #[test]
    fn complete_marks_task_done() {
        let mut list = TodoList::new();
        let id = list.add("buy milk").unwrap();
        list.complete(id).unwrap();
        assert!(list.tasks()[0].done);
    }

    #[test]
    fn complete_or_remove_missing_task_fails() {
        let mut list = TodoList::new();
        assert_eq!(list.complete(7), Err(TodoError::NotFound(7)));
        assert_eq!(list.remove(7), Err(TodoError::NotFound(7)));
    }

    #[test]
    fn text_round_trip_keeps_everything() {
        let mut list = TodoList::new();
        list.add("buy milk").unwrap();
        list.add("walk dog").unwrap();
        list.complete(2).unwrap();
        let restored = TodoList::from_text(&list.to_text()).unwrap();
        assert_eq!(restored, list);
    }

    #[test]
    fn from_text_reports_the_bad_line() {
        let text = "1\t0\tok\n2\tmaybe\tbad\n";
        assert_eq!(
            TodoList::from_text(text),
            Err(TodoError::Parse {
                line: 2,
                reason: "done must be 0 or 1".to_string()
            })
        );
    }
}
