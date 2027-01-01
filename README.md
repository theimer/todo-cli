# todo: a practice software factory

A fork of a tiny Rust to-do CLI. The app is deliberately simple; the point is the
factory around it: tests, CI, agent rules, and specs.

```
cargo run -- add buy milk
cargo run -- list
cargo run -- done 1
```

## How the factory is wired

| Factory stage    | Where it lives                              |
|------------------|---------------------------------------------|
| Spec             | GitHub issues (template in `.github/ISSUE_TEMPLATE`) |
| Shared context   | `CLAUDE.md`                                 |
| Agent            | Claude Code GitHub Action (`/install-github-app`) |
| Automated checks | `.github/workflows/ci.yml`: fmt, clippy, tests |
| Review gate      | You, plus branch protection on `main`       |

## Setup

1. Create a new GitHub repo and push this folder to it.
2. In the repo's settings, add a branch protection rule for `main` that
   requires the `check` job to pass before merging.
3. Run `claude` in this folder, then `/install-github-app`, and merge the
   pull request it opens.
4. Open a new issue with the text in `FIRST_ISSUE.md` and comment
   `@claude implement this`.
