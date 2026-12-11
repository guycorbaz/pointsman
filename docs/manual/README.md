# Pointsman user manual

The user manual, written in LaTeX (KOMA-Script `scrbook`, LuaLaTeX) for quality PDF output.

## Build

Requires TeX Live with LuaLaTeX and `latexmk`.

```sh
make          # builds build/pointsman-manual.pdf
make check    # fails while placeholder sections remain
make clean
```

## Layout

- `pointsman-manual.tex` — the main document; one `\input` per chapter.
- `pointsman.sty` — fonts, colours, headings and callouts (`note`, `warning`, `placeholder`).
- `version.tex` — the version shown on the title page.
- `chapters/` — one file per chapter.
- `images/` — screenshots and figures.

## Writing

- Use the PRD's shared nouns verbatim (Input, Document, Queue, Entry, Route, Destination, …); see `chapters/02-concepts.tex`.
- Mark unwritten text with a `placeholder` box. The content is written in epic E07, once Pointsman is usable.
- Never put real paths, names, addresses or credentials in examples; use placeholders.
