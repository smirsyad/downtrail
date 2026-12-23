# Downtrail design direction

What Downtrail looks like and why. Read this before changing the UI, the README or the store text.
Every look decision has a one-line reason here; if a change can't give one, it doesn't go in.

Reading this as: a Windows desktop download manager for people who download big files often and
leave it open beside their work, in a calm native-Windows style with one brand moment (the
streaks behind the logo).

Dial: ENERGY 2 / RHYTHM 1 / MOTION 3

- **ENERGY 2:** quiet neutral surfaces, one accent, one bright brand area. A tool you glance at
  shouldn't shout.
- **RHYTHM 1:** the same list, panel and dialog structure everywhere, because a utility should
  be predictable.
- **MOTION 3:** things move to explain cause and effect (where a download went, what finished,
  where a dialog came from). Reduce motion turns all of it off. It is on automatically when
  Windows' "Animation effects" is off.

## Identity

- **Motif:** the trail. Warp streaks fly out of the logo while something downloads, across
  the whole logo area and behind the name; more parts, more streaks; faster speed, longer
  streaks. It's the one place the app is decorative, and
  it shows state (activity and speed) rather than filling space.
- **Brand gradient** (violet #8B5CFF, blue #5B7CFF, cyan #17C3F2): the logo's own colours.
  Used only for the logo, the wordmark's "trail" and the streaks. It's never a background, a
  button or a progress bar: everything that is downloading wears the accent.
- **Name and voice:** plain words, sentence case, no hype. Errors say what happened and what
  to do ("The file isn't on the server any more (404)", then "Refresh link…").

## Colour

- **Neutrals:** each of the 8 themes has its own neutral set (bg, sidebar, surface, surface2,
  border, text, secondary text, faint text). Themes exist so people can match Windows and their
  taste; they change only neutrals.
- **One accent** (ByteRush blue by default, 5 more presets, or the Windows accent): selection,
  focus, primary buttons, links. Zero accents reads sterile; more than one competes.
- **Status colours** (green done, amber paused, red failed): state only, always with a word
  or icon beside them, never colour alone.
- **Default theme Graphite (dark):** the app sits open for hours next to other windows, and the
  streaks need a dark sky. Daylight, Paper and Frost are full light themes, and System follows
  Windows.

## Contrast (enforced by tests in `src/ui/theme.rs`)

- Body text 7:1, secondary text 5.5:1, faint text and status colours 4.5:1, on every surface,
  hovered row and selected row, and inside status pills.
- Accent as text uses `accent_text`: the accent moved just far enough to read at 4.5:1. Accent
  behind text uses `accent_fill`: deepened until its label reads at 4.5:1, hovered too.
- Red danger buttons get the same treatment (`fill_under`). Focus rings use `accent_text`.
- Any new colour pair needs a line in `rows_pills_and_accents_are_readable` or
  `every_theme_is_readable`.

## Type

- **Segoe UI Variable** (Segoe UI on Windows 10), with Microsoft YaHei, Yu Gothic and the rest for
  CJK. The app should feel like part of Windows, and these fonts are already on every PC.
- Sizes: 14 body, 12 to 12.5 secondary and pills, 20 dialog titles. No monospace except for
  hashes and links in the log.
- Section labels in the sidebar are small uppercase (LIBRARY, QUEUES) with normal tracking.
  That's the Windows convention for nav groups.

## Shape and depth

- **Radius:** 6 to 8 for controls (buttons, inputs, pills), 10 for the Add pill and cards, 12 for
  toasts, 16 for dialogs. Larger means further from the page.
- **Shadows** mark elevation only: dialogs, menus, toasts, and something being dragged or
  flying. Nothing flat on the page gets one.
- **Glow** in two places only: the nearest streaks (depth) and the live point on the speed graph
  (the current value). Buttons don't glow.

## Icons

- Drawn as vector shapes in `widgets.rs`, one set, 1.6 px strokes. No icon library, no
  sparkles, stars, lightning or robots. Every icon names a real thing (folder, link, queue).
- Icon-only buttons always have a name (hover text and the screen reader label).

## The trail

One line runs from the Add button down the list to the speed in the status bar. It is what the
app looks like. It crosses the details panel faintly: the panel has no rows or states to tie
together, so there the line only leads on to the speed.

- Each download has a mark on the line. A state differs in shape as well as colour (ring, arrow,
  bars, check, cross), and pointing at the mark or a screen reader gives the word.
- With the list sorted by date added, "Up next" (dashed line) and "Now" come before the dates.
- Running is the strongest mark (a solid accent disc). Done is a tinted disc with no full bar
  or "100%" beside it: the past shouldn't outshout the present.
- The row says the numbers. The details panel adds only what the row doesn't, on a neutral
  card: no repeat of the row's mark, time or icon.
- The marks in the sidebar are the same ones.

## Motion and its purpose

Each of these has a reason. Anything new needs one too, and stops when Reduce motion is on.

| Motion | Why |
|---|---|
| Streaks behind the logo | Shows that something is downloading, and how fast |
| Running progress bar shimmer | Separates "running" from "paused at the same %" |
| Dialog grows from where it was opened, and fades | Shows what opened it; closing returns it there |
| New download flies from the button to its row | Shows where it went in a long list |
| Removed rows fly to the bin, rows glide on sort or filter | Keeps your place; shows what changed |
| Toast slides in from the corner | Draws the eye once, then stays still |
| Checksum mark stamps in | Confirms a result that arrived later |
| Confetti (big download or queue done; off in Settings) | A rare finish worth noticing |
| Status pill dot pulses while downloading | Live state at a glance |
| Scroll arrow bobs | Says there's more below |
| Green ring from the logo when everything finished | Tells you it's done without a notification |
| "New best" chip: one light sweep | Marks a record speed when it happens |
| Rings of the new accent from the click (theme or accent change) | Connects the choice to the whole window changing colour |
| Play and pause morph; icons react a little to hover | The control's state changes in place |

Not used: bounce or overshoot on things that just appear, motion stacked for its own sake
(fade + slide + scale + bounce together), and motion while idle.

## Keyboard and screen readers

- Everything works from the keyboard: Tab order follows the layout, Enter or Space presses,
  Escape closes dialogs and menus, arrows move in lists.
- A focus ring (2 px, `accent_text`) shows only during keyboard use.
- Toasts can be reached with Shift+Tab; a focused toast doesn't time out.
- Every control has an accessible name; toasts are live regions (errors assertive).

## Words

- No em dashes. In prose use a comma, colon, period or parentheses; for "no value" use a faint
  en dash (`util::NO_VALUE`) or a word ("No limit"). In the list, a cell that only counts while
  a download runs (speed, time left) stays blank.
- No buzzwords (seamless, powerful, next-generation, revolutionary, effortless) and no generic
  buttons ("Get started", "Learn more"). Buttons say what they do.
- Numbers in the README are measured, and say how. If it wasn't measured, it isn't claimed.

## Code comments

- A comment says why, or the trap: a platform quirk, a protocol rule, a performance cost. Not
  what the next line does.
- No banner or separator lines; a plain one-line `// Section` label is enough. No end markers,
  emoji or step narration.
