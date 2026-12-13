#!/usr/bin/env python3
"""Checks the chapters of the manual against writing-guide.md: lengths, the three parts of
each section, words to avoid, unknown labels, and placeholders. Standard library only."""

import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
SENTENCE, STEP, SENTENCES = 25, 20, 5
PARTS = ["concept", "howto", "rules"]
# Chapters without procedures.
FREE = {"00-titlepage", "01-introduction", "02-concepts", "07-troubleshooting"}


def blank(match):
    """Removes a match and keeps its lines, so that line numbers stay right."""
    return "\n" * match.group().count("\n")


def plain(text):
    """The words a reader sees; a piece of code or a quotation counts as one."""
    text = re.sub(r"\\(?:cmd|filepath|enquote)\{(?:[^{}]|\{[^{}]*\})*\}", "CODE", text)
    text = re.sub(r"\\(?:ref|label|pageref)\{[^}]*\}", "REF", text)
    text = re.sub(r"\\(?:ui|term|emph|textbf|caption|tablehead)\b", "", text)
    text = re.sub(r"\\[a-zA-Z]+\*?(?:\[[^\]]*\])?", " ", text)
    return re.sub(r"[{}~\\]", " ", text)


def sentences(text):
    parts = re.split(r"(?<=[.!?:])\s+(?=[A-Z(])", plain(text).strip())
    return [part for part in parts if re.search(r"\w", part)]


def words(sentence):
    return len(re.findall(r"[\w'’./-]*\w[\w'’./-]*", sentence))


def units(source):
    """Yields (line, kind, text): paragraphs, list items, steps and table cells."""
    source = re.sub(r"(?<!\\)%.*", "", source)
    for name in ("lstlisting", "figure"):
        source = re.sub(
            rf"\\begin\{{{name}\}}.*?\\end\{{{name}\}}", blank, source, flags=re.S
        )
    source = re.sub(r"\\(?:chapter|section|subsection)\*?\{[^\n]*", "", source)
    kinds, buffer, start, kind = [], [], 1, "paragraph"

    def flush():
        text = " ".join(buffer)
        buffer.clear()
        return [(start, kind, cell) for cell in re.split(r"(?<!\\)&|\\\\", text)]

    for number, line in enumerate(source.split("\n"), 1):
        begin = re.match(r"\s*\\begin\{(\w+)\}", line)
        end = re.match(r"\s*\\end\{(\w+)\}", line)
        item = re.match(r"\s*\\(?:item|glossaryterm)\b", line)
        if begin or end or item or not line.strip():
            if buffer:
                yield from flush()
            if begin:
                kinds.append(begin.group(1))
            elif end and kinds:
                kinds.pop()
            start, kind = number, "step" if kinds and kinds[-1] == "steps" else "paragraph"
            if item:
                buffer.append(re.sub(r"^\s*\\(?:item|glossaryterm)\b", "", line))
        else:
            if not buffer:
                start = number
            buffer.append(line)
    if buffer:
        yield from flush()


def structure(source):
    source = re.sub(r"(?<!\\)%.*", "", source)
    for match in re.finditer(r"\\section\{([^\n]*)\}(.*?)(?=\\section\{|\Z)", source, re.S):
        found = re.findall(r"\\(concept|howto|rules)\b", match.group(2))
        if found != PARTS:
            line = source[: match.start()].count("\n") + 1
            yield line, f"section {match.group(1)!r} has the parts {found}, not {PARTS}"


def main():
    problems = []
    glossary = (HERE / "chapters/02-concepts.tex").read_text()
    avoid = [
        word.strip()
        for entry in re.findall(r"\\glossaryterm\{[^}]*\}\{[^}]*\}\{([^}]*)\}", glossary)
        for word in entry.split(";")
        if word.strip()
    ]
    catalogues = (HERE / "../../locales/en").resolve().glob("*.ftl")
    labels = "\n".join(path.read_text() for path in sorted(catalogues))
    for path in sorted((HERE / "chapters").glob("*.tex")):
        source = path.read_text()
        add = lambda line, text: problems.append(f"chapters/{path.name}:{line}: {text}")
        for number, line in enumerate(source.split("\n"), 1):
            if r"\begin{placeholder}" in line:
                add(number, "a placeholder remains")
            for label in re.findall(r"\\ui\{([^}]*)\}", line):
                if label.replace("\\", "") not in labels:
                    add(number, f"no such label in locales/en: {label!r}")
            visible = re.sub(r"\\glossaryterm\{.*|\\(?:cmd|filepath)\{[^}]*\}", "", line)
            for word in avoid:
                if re.search(rf"\b{re.escape(word)}\b", visible, re.I):
                    add(number, f"word to avoid: {word!r}")
        if path.stem not in FREE:
            for line, text in structure(source):
                add(line, text)
        if path.stem == "00-titlepage":
            continue
        for line, kind, text in units(source):
            found = sentences(text)
            limit = STEP if kind == "step" else SENTENCE
            for sentence in found:
                if words(sentence) > limit:
                    add(line, f"{kind}: {words(sentence)} words, limit {limit}: {sentence[:70]}…")
            if len(found) > SENTENCES:
                add(line, f"{len(found)} sentences, limit {SENTENCES}")
    print("\n".join(problems) or "The manual follows the measured rules of the guide.")
    return bool(problems)


if __name__ == "__main__":
    sys.exit(main())
