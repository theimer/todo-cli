//! A tiny to-do list library used by the `todo` CLI.
//!
//! Tasks are stored as plain text, one task per line:
//! `id<TAB>done<TAB>title`, where `done` is `0` or `1`. A task with a due
//! date has a fourth field, `YYYY-MM-DD`. A task with a priority other than
//! `normal` has a fifth field (`low` or `high`); its fourth field is empty if
//! there is no due date. Lines without the extra fields still load, and
//! their priority is `normal`.

use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Priority {
    Low,
    #[default]
    Normal,
    High,
}

impl Priority {
    pub fn as_str(self) -> &'static str {
        match self {
            Priority::Low => "low",
            Priority::Normal => "normal",
            Priority::High => "high",
        }
    }
}

impl FromStr for Priority {
    type Err = TodoError;

    fn from_str(s: &str) -> Result<Self, TodoError> {
        match s {
            "low" => Ok(Priority::Low),
            "normal" => Ok(Priority::Normal),
            "high" => Ok(Priority::High),
            _ => Err(TodoError::InvalidPriority(s.to_string())),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub id: usize,
    pub title: String,
    pub done: bool,
    pub due: Option<String>,
    pub priority: Priority,
}

#[derive(Debug, PartialEq, Eq)]
pub enum TodoError {
    EmptyTitle,
    InvalidDate(String),
    InvalidPriority(String),
    NotFound(usize),
    Parse { line: usize, reason: String },
}

impl fmt::Display for TodoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TodoError::EmptyTitle => write!(f, "task title cannot be empty"),
            TodoError::InvalidDate(d) => {
                write!(f, "'{d}' is not a valid date (use YYYY-MM-DD)")
            }
            TodoError::InvalidPriority(p) => {
                write!(f, "'{p}' is not a valid priority (use low, normal or high)")
            }
            TodoError::NotFound(id) => write!(f, "no task with id {id}"),
            TodoError::Parse { line, reason } => {
                write!(f, "could not read task file at line {line}: {reason}")
            }
        }
    }
}

impl std::error::Error for TodoError {}

/// Checks that `s` is a real calendar date in `YYYY-MM-DD` form.
pub fn validate_date(s: &str) -> Result<(), TodoError> {
    let bad = || TodoError::InvalidDate(s.to_string());
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return Err(bad());
    }
    let digits = |r: std::ops::Range<usize>| -> Result<u32, TodoError> {
        let part = &b[r];
        if part.iter().all(u8::is_ascii_digit) {
            Ok(part.iter().fold(0, |n, d| n * 10 + u32::from(d - b'0')))
        } else {
            Err(bad())
        }
    };
    let (year, month, day) = (digits(0..4)?, digits(5..7)?, digits(8..10)?);
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return Err(bad()),
    };
    if day < 1 || day > max_day {
        return Err(bad());
    }
    Ok(())
}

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
        self.add_with_due(title, None)
    }

    /// Like `add`, with an optional `YYYY-MM-DD` due date. An invalid date
    /// is an error and nothing is added.
    pub fn add_with_due(&mut self, title: &str, due: Option<&str>) -> Result<usize, TodoError> {
        self.add_full(title, due, Priority::Normal)
    }

    /// Like `add_with_due`, with a priority as well.
    pub fn add_full(
        &mut self,
        title: &str,
        due: Option<&str>,
        priority: Priority,
    ) -> Result<usize, TodoError> {
        if let Some(d) = due {
            validate_date(d)?;
        }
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
            due: due.map(str::to_string),
            priority,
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

    /// Marks a done task as not done. Returns `true` if the task was done
    /// (and is now reopened), `false` if it was not done to begin with.
    pub fn reopen(&mut self, id: usize) -> Result<bool, TodoError> {
        let task = self
            .tasks
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or(TodoError::NotFound(id))?;
        let was_done = task.done;
        task.done = false;
        Ok(was_done)
    }

    pub fn remove(&mut self, id: usize) -> Result<Task, TodoError> {
        let index = self
            .tasks
            .iter()
            .position(|t| t.id == id)
            .ok_or(TodoError::NotFound(id))?;
        Ok(self.tasks.remove(index))
    }

    /// Removes every completed task and returns how many were removed.
    /// Remaining tasks keep their ids.
    pub fn clear_done(&mut self) -> usize {
        let before = self.tasks.len();
        self.tasks.retain(|t| !t.done);
        before - self.tasks.len()
    }

    pub fn tasks(&self) -> &[Task] {
        &self.tasks
    }

    /// Returns `(total, done)`: the number of tasks and how many are done.
    pub fn counts(&self) -> (usize, usize) {
        let done = self.tasks.iter().filter(|t| t.done).count();
        (self.tasks.len(), done)
    }

    /// Tasks ordered by due date, earliest first. Tasks without a due date
    /// come last, and ties are ordered by id.
    pub fn sorted_by_due(&self) -> Vec<&Task> {
        let mut tasks: Vec<&Task> = self.tasks.iter().collect();
        // `YYYY-MM-DD` strings sort the same as the dates they represent.
        tasks.sort_by(|a, b| {
            let key = |t: &Task| (t.due.is_none(), t.due.clone(), t.id);
            key(a).cmp(&key(b))
        });
        tasks
    }

    pub fn to_text(&self) -> String {
        self.tasks
            .iter()
            .map(|t| {
                let done = u8::from(t.done);
                match (&t.due, t.priority) {
                    (Some(d), Priority::Normal) => {
                        format!("{}\t{done}\t{}\t{d}\n", t.id, t.title)
                    }
                    (None, Priority::Normal) => format!("{}\t{done}\t{}\n", t.id, t.title),
                    (d, p) => {
                        let d = d.as_deref().unwrap_or("");
                        format!("{}\t{done}\t{}\t{d}\t{}\n", t.id, t.title, p.as_str())
                    }
                }
            })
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
            let mut parts = line.splitn(5, '\t');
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
            let due = match parts.next() {
                Some("") | None => None,
                Some(d) => {
                    validate_date(d).map_err(|_| err("bad due date"))?;
                    Some(d.to_string())
                }
            };
            let priority = match parts.next() {
                Some(p) => p.parse().map_err(|_| err("bad priority"))?,
                None => Priority::Normal,
            };
            tasks.push(Task {
                id,
                title: title.to_string(),
                done,
                due,
                priority,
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
    fn reopen_marks_done_task_not_done() {
        let mut list = TodoList::new();
        let id = list.add("buy milk").unwrap();
        list.complete(id).unwrap();
        assert_eq!(list.reopen(id), Ok(true));
        assert!(!list.tasks()[0].done);
    }

    #[test]
    fn reopen_task_that_is_not_done_reports_false() {
        let mut list = TodoList::new();
        let id = list.add("buy milk").unwrap();
        assert_eq!(list.reopen(id), Ok(false));
        assert!(!list.tasks()[0].done);
    }

    #[test]
    fn reopen_missing_task_fails() {
        let mut list = TodoList::new();
        assert_eq!(list.reopen(7), Err(TodoError::NotFound(7)));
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

    #[test]
    fn valid_dates_are_accepted_including_leap_days() {
        for d in ["2027-01-15", "2028-02-29", "2000-02-29", "2027-12-31"] {
            assert_eq!(validate_date(d), Ok(()), "{d}");
        }
    }

    #[test]
    fn invalid_dates_are_rejected() {
        for d in [
            "2027-02-30",
            "2027-02-29",
            "2100-02-29",
            "2027-13-01",
            "2027-00-10",
            "2027-04-31",
            "2027-01-00",
            "2027-1-15",
            "27-01-15",
            "2027/01/15",
            "2027-01-1a",
            "",
            "+027-01-15",
        ] {
            assert_eq!(
                validate_date(d),
                Err(TodoError::InvalidDate(d.to_string())),
                "{d}"
            );
        }
    }

    #[test]
    fn add_with_due_stores_date_and_rejects_bad_ones() {
        let mut list = TodoList::new();
        assert_eq!(list.add_with_due("a", Some("2028-02-29")), Ok(1));
        assert_eq!(list.tasks()[0].due.as_deref(), Some("2028-02-29"));
        assert!(list.add_with_due("b", Some("2027-02-30")).is_err());
        assert_eq!(list.tasks().len(), 1);
    }

    #[test]
    fn due_dates_survive_a_round_trip() {
        let mut list = TodoList::new();
        list.add_with_due("a", Some("2027-01-15")).unwrap();
        list.add("b").unwrap();
        let restored = TodoList::from_text(&list.to_text()).unwrap();
        assert_eq!(restored, list);
    }

    #[test]
    fn sorted_by_due_orders_earliest_first_undated_last_ties_by_id() {
        let mut list = TodoList::new();
        list.add("no date 1").unwrap();
        list.add_with_due("late", Some("2028-01-01")).unwrap();
        list.add_with_due("early", Some("2027-01-01")).unwrap();
        list.add("no date 2").unwrap();
        list.add_with_due("tie", Some("2027-01-01")).unwrap();
        let ids: Vec<usize> = list.sorted_by_due().iter().map(|t| t.id).collect();
        assert_eq!(ids, vec![3, 5, 2, 1, 4]);
        // The list itself stays in id order.
        let plain: Vec<usize> = list.tasks().iter().map(|t| t.id).collect();
        assert_eq!(plain, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn clear_done_removes_only_completed_tasks_and_keeps_ids() {
        let mut list = TodoList::new();
        list.add("a").unwrap();
        list.add("b").unwrap();
        list.add("c").unwrap();
        list.complete(1).unwrap();
        list.complete(3).unwrap();
        assert_eq!(list.clear_done(), 2);
        assert_eq!(list.tasks().len(), 1);
        assert_eq!(list.tasks()[0].id, 2);
    }

    #[test]
    fn clear_done_with_nothing_completed_removes_nothing() {
        let mut list = TodoList::new();
        list.add("a").unwrap();
        assert_eq!(list.clear_done(), 0);
        assert_eq!(list.tasks().len(), 1);
    }

    #[test]
    fn counts_of_an_empty_list_are_zero() {
        assert_eq!(TodoList::new().counts(), (0, 0));
    }

    #[test]
    fn counts_reports_total_and_done() {
        let mut list = TodoList::new();
        list.add("a").unwrap();
        list.add("b").unwrap();
        list.add("c").unwrap();
        assert_eq!(list.counts(), (3, 0));
        list.complete(2).unwrap();
        assert_eq!(list.counts(), (3, 1));
    }

    #[test]
    fn old_three_field_files_still_load() {
        let list = TodoList::from_text("1\t0\tbuy milk\n2\t1\twalk dog\n").unwrap();
        assert_eq!(list.tasks()[0].due, None);
        assert_eq!(list.tasks()[1].title, "walk dog");
    }

    #[test]
    fn priority_parses_the_three_values_and_rejects_others() {
        assert_eq!("low".parse(), Ok(Priority::Low));
        assert_eq!("normal".parse(), Ok(Priority::Normal));
        assert_eq!("high".parse(), Ok(Priority::High));
        assert_eq!(
            "urgent".parse::<Priority>(),
            Err(TodoError::InvalidPriority("urgent".to_string()))
        );
        assert!("High".parse::<Priority>().is_err());
    }

    #[test]
    fn tasks_default_to_normal_priority() {
        let mut list = TodoList::new();
        list.add("a").unwrap();
        list.add_with_due("b", Some("2027-01-15")).unwrap();
        assert!(list.tasks().iter().all(|t| t.priority == Priority::Normal));
    }

    #[test]
    fn priorities_survive_a_round_trip_with_and_without_due_dates() {
        let mut list = TodoList::new();
        list.add_full("a", None, Priority::High).unwrap();
        list.add_full("b", Some("2027-01-15"), Priority::Low)
            .unwrap();
        list.add_full("c", Some("2027-01-16"), Priority::Normal)
            .unwrap();
        list.add_full("d", None, Priority::Normal).unwrap();
        let text = list.to_text();
        assert_eq!(
            text,
            "1\t0\ta\t\thigh\n2\t0\tb\t2027-01-15\tlow\n\
             3\t0\tc\t2027-01-16\n4\t0\td\n"
        );
        assert_eq!(TodoList::from_text(&text).unwrap(), list);
    }

    #[test]
    fn old_files_with_and_without_due_dates_load_as_normal_priority() {
        let list = TodoList::from_text("1\t0\ta\n2\t1\tb\t2027-01-15\n").unwrap();
        assert!(list.tasks().iter().all(|t| t.priority == Priority::Normal));
        assert_eq!(list.tasks()[1].due.as_deref(), Some("2027-01-15"));
    }

    #[test]
    fn bad_priority_in_a_file_is_reported() {
        assert_eq!(
            TodoList::from_text("1\t0\ta\t\turgent\n"),
            Err(TodoError::Parse {
                line: 1,
                reason: "bad priority".to_string()
            })
        );
    }
}
