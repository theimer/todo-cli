# Project rules for agents

This is a small Rust to-do CLI. It is a practice project for running a
software factory, so following these rules matters more than speed.

## Commands

- Build: `cargo build`
- Test: `cargo test`
- Before every commit, all three of these must pass:
  `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings`, `cargo test`

## Layout

- `src/lib.rs`: all the logic (the `TodoList` type and the file format). Unit tests live at the bottom.
- `src/main.rs`: argument parsing and printing only. Keep logic out of it.
- `tests/cli.rs`: end-to-end tests that run the real binary.

## Rules

- Every behaviour change needs a test. Bug fixes start with a failing test.
- Do not add dependencies. If you think one is truly needed, stop and explain why in the PR instead of adding it.
- Do not edit `.github/workflows/` or this file unless the issue asks you to.
- Do not change or delete an existing test to make it pass. If a test looks wrong, say so in the PR.
- The task file format must stay readable: old files must still load after any change.
- Errors go to stderr. Exit code 1 for errors, 2 for bad usage.
- Keep PRs small and focused on the one issue.

## Pull requests

When you finish work on an issue, open the pull request yourself with
`gh pr create --base main`, instead of only posting a "Create PR" link.
Put `Closes #<issue number>` in the description. Never merge it yourself.

In the PR description, include:
1. What changed and why, in two or three sentences.
2. How you tested it.
3. Anything you were unsure about or chose not to do. If there's nothing, write 'Nothing.'

## Lessons learned

Add a line here each time an agent makes a mistake worth preventing.

- Usage text is checked by a test: keep every description in one
  column and every line at most 80 characters.
