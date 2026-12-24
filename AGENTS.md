<!-- bmad:context -->
<!-- Verified 2026-12-11 against 6735a0f. Managed by bmad-project-context; edits inside this block are replaced on refresh. Keep anything you want preserved outside the markers. -->

## pointsman

Watches an inbox folder and routes each incoming file through configurable routes (copy to one or more destinations, then remove the source), with a web UI so it can be used from several places, packaged as a Docker container. Rust. Early development, in use: intake, verified routing, queues opened by entries, folders chosen from the disk, undo, discard, incidents, retention (off by default), one email for each incident, one about new documents and a digest on chosen days (all off without a mail server) work; login does not exist yet. Planning artifacts live in `_bmad-output/`.

## Policy

- Never commit to `main`; work on a branch and open a pull request on GitHub (`origin`).
- Commit on your own when the change is clear; when unsure about scope or intent, ask before committing.
- Never commit tokens, passwords, keys or personal information: everything pushed lands on GitHub. Use placeholders in examples and keep real values in untracked local files covered by `.gitignore`.
- Write everything that lands in the repository in English — code, comments, docs, commit messages, PR descriptions, planning artifacts in `_bmad-output/` — even when the conversation is in French.

<!-- /bmad:context -->
- A new setting of the configuration ships with its help in English and in French (`locales/*/help.ftl`), and with the same facts in `docs/configuration.md`.

## Running and verifying

CI (`.github/workflows/ci.yml`) runs these commands on every push and pull request, plus a secret scan:

- Format: `cargo fmt --check`
- Lint: `cargo clippy --locked --all-targets -- -D warnings`
- Build: `cargo build --locked`
- Test: `cargo test --locked`
- Image: `docker build -t pointsman:local .`
- Manual: `make -C docs/manual check`, plain-language rules of `docs/manual/writing-guide.md`; `make -C docs/manual` builds the PDF (LuaLaTeX, not in CI)

Run it with `mkdir -p data && POINTSMAN_DATA=data cargo run`, then open <http://localhost:8080>; `POINTSMAN_PORT` changes the port. `POINTSMAN_DATA` names the folder of the database (default `/data`); it must exist, and git ignores `/data/`. `examples/pointsman.toml` is a configuration to import.

The release workflow runs two more checks, which also run locally on any image:

- Smoke test: `scripts/smoke-test.sh pointsman:local <crate version>`
- Image secret scan: `scripts/scan-image.sh pointsman:local`; it needs `gitleaks`, in the version `ci.yml` pins

`docker compose up` runs the published image, with the settings of an untracked `.env` copied from `.env.example`.

## Releasing

Pushing a tag `v0.Y.Z` or `v0.Y.Z-suffix` runs `.github/workflows/release.yml`: it builds the image, scans it, smoke-tests it, then pushes that same image to Docker Hub as `gcorbaz/pointsman:<tag without v>` and creates a GitHub pre-release.

- Update the chapters of `docs/manual/` that the release changes, and attach the PDF to the GitHub release as `pointsman-manual-<version>.pdf`. `README.md` links to that PDF twice: set the new version there. The site (`site/index.html`, `site/fr/index.html`) links to it twice in each language: set the version there too; `.github/workflows/pages.yml` publishes `site/` to GitHub Pages on each push to `main`.
- `version` in `Cargo.toml` must equal the tag without its suffix, or the smoke test fails and nothing is pushed.
- Only `0.x` versions are released, and `latest` is never pushed.
- A pushed tag publishes publicly: push one only with the administrator's agreement.
