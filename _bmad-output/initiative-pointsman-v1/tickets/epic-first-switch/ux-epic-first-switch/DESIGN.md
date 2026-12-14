---
name: Pointsman
description: Sober, server-rendered triage and configuration UI for a LAN-only document switch. Standalone tokens set by E02 until an initiative ux-system adopts them.
status: final
created: "2026-12-11"
updated: "2026-12-12"
sources:
  - ../epic-first-switch.md
  - ../../../arch-spine-pointsman/arch-spine-pointsman.md
colors:
  surface: '#F6F6F3'
  surface-raised: '#FFFFFF'
  surface-sunken: '#E6E8EB'
  ink: '#1C1F23'
  ink-muted: '#55606E'
  border: '#D5D9DE'
  border-strong: '#9AA3AE'
  primary: '#1F5FAD'
  primary-ink: '#FFFFFF'
  primary-surface: '#E7EFF9'
  success: '#1D7A44'
  success-surface: '#E6F4EB'
  danger: '#B42318'
  danger-surface: '#FCEBEA'
  warning: '#7A5200'
  warning-surface: '#FFF3D6'
  focus-ring: '#1F5FAD'
typography:
  body:
    fontFamily: 'system-ui, -apple-system, "Segoe UI", Roboto, "Noto Sans", sans-serif'
    fontSize: 16px
    fontWeight: '400'
    lineHeight: '1.5'
  label:
    fontFamily: '{typography.body.fontFamily}'
    fontSize: 14px
    fontWeight: '600'
    lineHeight: '1.4'
  small:
    fontFamily: '{typography.body.fontFamily}'
    fontSize: 13px
    fontWeight: '400'
    lineHeight: '1.4'
  title:
    fontFamily: '{typography.body.fontFamily}'
    fontSize: 20px
    fontWeight: '600'
    lineHeight: '1.3'
  entry-label:
    fontFamily: '{typography.body.fontFamily}'
    fontSize: 17px
    fontWeight: '600'
    lineHeight: '1.3'
  mono:
    fontFamily: 'ui-monospace, "SF Mono", Menlo, Consolas, monospace'
    fontSize: 14px
    fontWeight: '400'
    lineHeight: '1.45'
rounded:
  sm: 4px
  md: 6px
  full: 9999px
spacing:
  '1': 4px
  '2': 8px
  '3': 12px
  '4': 16px
  '5': 24px
  '6': 32px
  touch-target: 44px
  nav-height: 52px
  entry-panel-width: 340px
components:
  nav-bar:
    background: '{colors.ink}'
    foreground: '{colors.surface-raised}'
    height: '{spacing.nav-height}'
  entry-button:
    background: '{colors.surface-raised}'
    foreground: '{colors.ink}'
    border: '{colors.border-strong}'
    radius: '{rounded.md}'
    minHeight: '{spacing.touch-target}'
    labelType: '{typography.entry-label}'
    descriptionType: '{typography.small}'
    hoverBackground: '{colors.primary-surface}'
    activeBorder: '{colors.primary}'
  button-primary:
    background: '{colors.primary}'
    foreground: '{colors.primary-ink}'
    radius: '{rounded.sm}'
    minHeight: '{spacing.touch-target}'
  button-secondary:
    background: '{colors.surface-raised}'
    foreground: '{colors.ink}'
    border: '{colors.border-strong}'
    radius: '{rounded.sm}'
    minHeight: '{spacing.touch-target}'
  preview-frame:
    background: '{colors.surface-sunken}'
    border: '{colors.border}'
  result-banner-success:
    background: '{colors.success-surface}'
    foreground: '{colors.ink}'
    accent: '{colors.success}'
  result-banner-danger:
    background: '{colors.danger-surface}'
    foreground: '{colors.ink}'
    accent: '{colors.danger}'
  result-banner-pending:
    background: '{colors.primary-surface}'
    foreground: '{colors.ink}'
    accent: '{colors.primary}'
  notice-warning:
    background: '{colors.warning-surface}'
    foreground: '{colors.ink}'
    accent: '{colors.warning}'
  field-error:
    foreground: '{colors.danger}'
    border: '{colors.danger}'
    type: '{typography.small}'
  route-step-row:
    background: '{colors.surface-raised}'
    border: '{colors.border}'
    radius: '{rounded.sm}'
    minHeight: '{spacing.touch-target}'
  code-excerpt:
    background: '{colors.surface-sunken}'
    type: '{typography.mono}'
  condition-panel:
    background: '{colors.warning-surface}'
    foreground: '{colors.ink}'
    accent: '{colors.warning}'
    border: '{colors.warning}'
    radius: '{rounded.md}'
  inline-confirm:
    background: '{colors.surface-raised}'
    border: '{colors.border-strong}'
    radius: '{rounded.md}'
  condition-badge:
    background: '{colors.warning-surface}'
    foreground: '{colors.warning}'
    radius: '{rounded.full}'
    type: '{typography.small}'
  consumer-tag:
    foreground: '{colors.ink-muted}'
    border: '{colors.border-strong}'
    radius: '{rounded.full}'
    type: '{typography.small}'
  notice-danger:
    background: '{colors.danger-surface}'
    foreground: '{colors.ink}'
    accent: '{colors.danger}'
---

# Pointsman — Design (E02 standalone tokens)

No initiative `ux-system` and no corporate `DESIGN.md` exist, so E02 sets the first tokens. They are kept small on purpose: an initiative `ux-system` (or the next epic that adds screens) adopts or replaces them. See [System impact](ux-epic-first-switch.md#system-impact-and-deferred).

## Brand & Style

Pointsman is a tool a person uses for 30 seconds at a time: look at a document, pick where it goes, move on. The interface stays quiet so the document preview carries the screen. One accent colour (`{colors.primary}`) marks what a person can act on; green and red appear only for routing outcomes and errors. No brand imagery, no illustrations, no web fonts (AD-3: nothing loads from outside the container; the system font stack costs nothing).

## Colors

- `{colors.surface}` is the page background; `{colors.surface-raised}` holds panels, entries and forms; `{colors.surface-sunken}` frames the preview and code excerpts, so the document page stands out.
- `{colors.ink}` and `{colors.ink-muted}` are the only text colours on neutral surfaces. `{colors.ink-muted}` holds metadata (intake time, size, input) and entry descriptions.
- `{colors.primary}` is for actionable things: primary buttons, focus ring, the hover/active border of an entry. It is never used for status.
- `{colors.success}`, `{colors.danger}` and `{colors.warning}` are status colours. Each is used as a 4px left accent bar plus an icon and words on its `*-surface` background. Colour never carries the meaning alone.
- Light mode only in E02. Dark mode is deferred (no input asks for it).

## Typography

System font stack only. Body text is 16px: the screens are read on an iPad at arm's length. Entry labels use `{typography.entry-label}` (17px, semibold) because they are the one choice the person makes. Paths, ids and TOML excerpts use `{typography.mono}`.

## Layout & Spacing

4px base scale (`{spacing.1}` to `{spacing.6}`). Every tappable control is at least `{spacing.touch-target}` high, for iPad Safari. The queue view's entry panel is `{spacing.entry-panel-width}` wide on wide screens; the preview takes the rest. Breakpoints and reflow rules live in [EXPERIENCE.md#responsive-and-platform](EXPERIENCE.md#responsive-and-platform).

## Elevation & Depth

Flat. Panels separate by `{colors.border}` lines and surface tone, not shadows. The only overlay is the import confirmation step, rendered inline, not as a modal.

## Shapes

`{rounded.sm}` for buttons, inputs and step rows; `{rounded.md}` for entry buttons and banners; `{rounded.full}` for count badges.

## Components

- **nav-bar** — `{colors.ink}` bar, `{spacing.nav-height}` high: product name and version left; queue links with count badges; "Configuration" right. Reserved slots for later epics: History (E03), Incidents (E03/E06), Security events and Journal export (E06, administrator only), user menu and language (E06). Alert emails (E10) need no nav slot.
- **entry-button** — full-width block button: label in `{typography.entry-label}`, one-line description below in `{typography.small}` `{colors.ink-muted}`, truncated with an ellipsis at one line (full text in the accessible name). Border `{colors.border-strong}`; hover/focus background `{colors.primary-surface}`, border `{colors.primary}`. Busy state: all entry buttons dimmed to 50 % opacity and inert; the chosen one shows a spinner glyph.
- **preview-frame** — fills the preview column on a `{colors.surface-sunken}` backdrop; PDF in the browser's own viewer; images scaled to fit; an "Open in new tab" link always sits above the frame.
- **result-banner** — `success`, `danger` and `pending` variants: 4px left accent bar, icon, one sentence, an optional "Details" disclosure listing each destination with its outcome.
- **notice-warning** — non-blocking warnings (folder missing now, invalid active configuration).
- **field-error** — red text under the field, field border turns `{colors.danger}`, plus an error summary box at the top of the form.
- **route-step-row** — one action of a route: number, action, destination select, move up / move down / remove buttons (no drag).
- **code-excerpt** — the TOML line quoted under an import error, with the line number in the gutter.
- **condition-panel** (update after the reviews) — top of the entry column on the queue view: 4px `{colors.warning}` accent, icon, title in `{typography.label}`, one or two sentences, optional list of delivered copies, and room for an inline confirmation. One per document. Warning, not danger: the document is safe and waiting; it only needs a person's look.
- **inline-confirm** — a white box inside a panel or a Details list: one sentence naming the action and its object, one primary button (or danger for removing a copy) and "Cancel". Replaces the row it confirms; never a modal.
- **condition-badge** — pill beside the file name in the document header and in each document list row, repeating the condition title ("Partly delivered", "Held: same content already routed", "Verify before routing"); a lock glyph for "open on another screen".
- **consumer-tag** — neutral pill on destination list rows: "takes files", "keeps files", "not known", and "removes without asking" in the warning colour when set.
- **nav attention dot** — 8px dot after a queue's count badge when the queue holds a held or partly delivered document; the link's accessible name adds "needs attention".
- **notice-danger** — blocking-state notices on every page: server unreachable, intake paused for lack of free space.

## Do's and Don'ts

- Do keep the preview the largest thing on the queue view, at every width.
- Do show status with an icon and words, not colour alone.
- Don't load any font, icon set or script from outside the container (AD-3). Icons are inline SVG in templates or a local sprite.
- Don't use inline `style` attributes or `<style>` blocks in the real templates: the `default-src 'self'` policy (AD-3) blocks them. The HTML mockups in `mockups/` use inline CSS only because they are standalone files.
- Don't use modal dialogs on the triage path.
- Don't colour a held or partly delivered document red: it is not an error, it waits for a person. Red stays for a routing that just failed and for blocking notices.
- Don't put "remove a copy" among the entry buttons; it lives in the condition panel or the Details list, in danger style, behind an inline confirmation. Trash (E03) is an entry by decision; it sits last, separated from the other entries, and asks an inline confirmation. (2026-12-14: replaced in E03 by "Discard…", a button-link beside "Skip to next document" with a confirmation page, for whoever may use the queue; it is no entry.)
