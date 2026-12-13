# Writing guide of the manual

How to write the Pointsman manual. It applies to every new or rewritten text. Name this guide
in the prompt of every change or review that touches the manual.

## The standard

The guide follows **ISO 24495-1:2023**, *Plain language — Part 1: Governing principles and
guidelines*. A text is **relevant** (it gives readers what they need, and no more),
**findable**, **understandable** and **usable**. The limits below are ours, not those of the
standard.

| Unit | Limit |
| --- | --- |
| Sentence | 25 words |
| Step of a procedure | 20 words |
| Paragraph or list item | 5 sentences |

## One concept per section, in three parts

| Part | Macro | Content |
| --- | --- | --- |
| What it is | `\concept` | What it is, what it is for, what Pointsman does |
| How to do it | `\howto` | Numbered steps (`steps`), one action each |
| Rules and limits | `\rules` | Refusals, bounds, messages, effects, as a list or a table |

- The three parts are always there, in this order. When there is nothing to do, one sentence
  says so.
- A rule is written once. Elsewhere, refer to its section.
- Neighbouring refusals go into a table (`refusals`): what happens, why, what to do. Never
  invent a remedy.
- A screenshot goes into "How to do it", after the step that opens the page.

The chapters "Introduction", "Concepts" and "Troubleshooting" have no procedure and are free
of the three parts.

## Words

- Short sentences, one idea each. Active voice. Imperative in the steps.
- One name per thing: the one of the glossary, in `chapters/02-concepts.tex`. The check reads
  the words to avoid from the third argument of `\glossaryterm`.
- An element of the page is named by its exact label in `locales/en/`, with `\ui{…}`.
- No announcement ("This section describes…") and no transition.

## Facts

- Every rule is checked in the code or in the reference documents of `docs/` before it is
  written.
- The text says what is true today: no version number and no issue number.
- No name of another product, except the container tools that the installation needs.
- No real path, name, address or password: use placeholders, also in screenshots.

## Checks

`make check` measures the limits, the three parts and the words to avoid. CI runs it. The rest
is read by a person or a reviewer.
