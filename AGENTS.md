<!-- bmad:context -->
<!-- Verified 2026-12-11 against 6735a0f. Managed by bmad-project-context; edits inside this block are replaced on refresh. Keep anything you want preserved outside the markers. -->

## pointsman

Watches an inbox folder and routes each incoming file through configurable routes (copy to one or more destinations, then remove the source), with a web UI so it can be used from several places, packaged as a Docker container. Rust. Early development: the binary only serves a minimal page and `/health`. Planning artifacts live in `_bmad-output/`.

## Policy

- Never commit to `main`; work on a branch and open a pull request on GitHub (`origin`).
- Commit on your own when the change is clear; when unsure about scope or intent, ask before committing.
- Never commit tokens, passwords, keys or personal information: everything pushed lands on GitHub. Use placeholders in examples and keep real values in untracked local files covered by `.gitignore`.
- Write everything that lands in the repository in English — code, comments, docs, commit messages, PR descriptions, planning artifacts in `_bmad-output/` — even when the conversation is in French.

<!-- /bmad:context -->

## Running and verifying

CI (`.github/workflows/ci.yml`) runs these commands on every push and pull request, plus a secret scan:

- Format: `cargo fmt --check`
- Lint: `cargo clippy --locked --all-targets -- -D warnings`
- Build: `cargo build --locked`
- Test: `cargo test --locked`
- Image: `docker build -t pointsman:local .`

Run it with `cargo run`, then open <http://localhost:8080>; `POINTSMAN_PORT` changes the port.
