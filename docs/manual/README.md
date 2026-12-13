# Pointsman user manual

The user manual, written in LaTeX (KOMA-Script `scrbook`, LuaLaTeX) for quality PDF output.

## Build

Requires TeX Live with LuaLaTeX and `latexmk`.

```sh
make          # builds build/pointsman-manual.pdf
make check    # measures the rules of writing-guide.md; needs Python 3 only
make clean
```

## Layout

- `writing-guide.md` — how to write: plain language after ISO 24495-1, limits, three parts.
- `pointsman-manual.tex` — the main document; one `\input` per chapter.
- `pointsman.sty` — fonts, colours, headings, the three parts, callouts (`note`, `warning`, `placeholder`).
- `version.tex` — the version shown on the title page, read from `Cargo.toml`.
- `chapters/` — one file per chapter.
- `images/` — screenshots, made with invented documents.

## Writing

Follow [writing-guide.md](writing-guide.md). At each release, update the chapters that the
release changes, run `make check` and `make`, and attach the PDF to the GitHub release as
`pointsman-manual-<version>.pdf`. The PDF itself is not committed.
