# Add due dates to tasks

Paste this into a new GitHub issue, then comment `@claude implement this`.

---

## What

Let users give a task a due date when they add it, and show it in `todo list`.

## Acceptance criteria

- [ ] `todo add buy milk --due 2027-01-15` adds a task with that due date. The flag can come anywhere after `add`.
- [ ] Dates use the `YYYY-MM-DD` format and must be real calendar dates (`2027-02-30` is rejected; `2028-02-29` is accepted because 2028 is a leap year).
- [ ] An invalid date prints an error to stderr, exits with code 1, and does not add the task.
- [ ] `todo list` shows the date after the title, like `[ ] 1: buy milk (due 2027-01-15)`. Tasks without a date look the same as today.
- [ ] Task files written before this change still load correctly.
- [ ] Unit tests cover date validation, including leap years. CLI tests cover adding with a date, listing it, and the invalid-date error.

## Out of scope

- No new dependencies. Validate the date by hand.
- No sorting or filtering by date yet.
- No changing a task's date after it's created.
