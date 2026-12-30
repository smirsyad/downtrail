# Downtrail design direction

What Downtrail looks like and why. Read this before changing the UI, the README or the store text.
Every look decision has a one-line reason here; if a change can't give one, it doesn't go in.
The same rules drawn out, with every icon and mark: [design guideline (PDF)](docs/Downtrail-design-guideline.pdf).

Reading this as: a Windows desktop download manager for people who download big files often and
leave it open beside their work. The design language is transit wayfinding, because the app is
built around a line with a stop for each download: signs, stations and route colours say where
things are and where they are going. One brand moment (the streaks behind the logo).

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
  it shows state (activity and speed) rather than filling space. Reduce motion removes the
  streaks altogether rather than freezing them: a still dot says nothing.
- **App icon:** a station exit sign: white arrow and platform bar on line blue (#2F7DBF, a step
  brighter than the accent so it stands out on a taskbar), with no border. At 32 px
  and below (`assets/icon-small.svg`) the arrow is larger.
- **No gradients.** The logo, the wordmark and the streaks are flat colour, the way signs are
  printed. The wordmark is Overpass, with "trail" in the accent.
- **Name and voice:** plain words, sentence case, no hype. Errors say what happened and what
  to do ("The file isn't on the server any more (404)", then "Refresh link…").

## Colour

- **Neutrals:** each of the 8 themes has its own neutral set (bg, sidebar, surface, surface2,
  border, text, secondary text, faint text). Themes exist so people can match Windows and their
  taste; they change only neutrals.
- **One accent** (quiet line blue #2F6590 by default, 6 more presets including the old indigo, or
  the Windows accent): selection, focus, primary buttons, links, the route stripe. It is the colour
  of a station sign, muted so it can sit open all day.
- **Queue line colours:** the main queue wears the accent; other queues take one of five muted
  line colours, in the sidebar, on waiting rows and in the Queues window, so a queue is
  recognisable as a line. The name is always beside the colour.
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

- **Overpass** (built in, OFL), a typeface drawn from highway signs, with Segoe UI and the Windows
  CJK fonts behind it. Semibold for button labels, titles, the chosen item and the wordmark.
- Sizes: 14 body, 12 to 12.5 secondary and pills, 16 dialog titles (on the dark sign header), 13
  group titles. No monospace except for hashes and links in the log.
- Section labels are sentence case, never uppercase. A group title in a dialog has a 2 px line
  running on from it.

## Shape and depth

- **Radius:** 4 for controls, menus, cards, rows and toasts; 6 for dialogs. Signs have nearly
  square corners. Stations are round.
- **Borders:** 2 px on controls.
- **Buttons** are sign plates. Main actions (add, resume, pause, start queue, delete) carry their
  pictogram in a cell of its own, set off by a short divider that stops clear of the edges (a full
  one reads as a second button). Hover runs a route stripe along the bottom; pressed darkens.
- **Switches** are a line with two stops, with the word On or Off beside it. A choice of two to four
  is a line map with a station for each.
- **Checkboxes** are square signs with a tick, or a bar when only some are picked. **Number fields**
  are plates with minus and plus cells around the value. **Dropdowns** are plates with the chevron in
  a divided cell; their choices are stops on a line. **Sliders** are a line with a round stop to
  drag, blue up to the value, with a mark for each step when there are ten or fewer.
- **Progress bars** are 6 px with 2 px corners and no stop at the head, so they can't be taken for
  sliders. A stopped one is a tint inside an outline; a failed one ends in a buffer, with a gap after.
  The list and the Connections tab use the same bar. A line with stops is a map (the parts map), not
  a progress bar.
- **First run** is three optional steps as numbered stops down a rail; a done step gets a tick.
- **Dialogs** have a dark station-sign header in every theme: pictogram cell, title, close cell and
  a 3 px route stripe. Settings pages are stops down a rail at the left; the footer is pinned under
  a 2 px rule.
- **Sidebar:** the app's name sits on the same dark sign with a route stripe; headings have a line
  running on from them; the selected item has the stripe along its foot.
- **Shadows** mark elevation only: dialogs, menus, toasts, and something being dragged or
  flying. Nothing flat on the page gets one.
- **Glow** in two places only: the nearest streaks (depth) and the live point on the speed graph
  (the current value). Buttons don't glow.

## Icons

- Drawn as vector shapes in `widgets.rs`, one set on a 24 grid: 2 px strokes with square ends
  (1.6 below 13 px), solid transport symbols, like sign pictograms. No icon library, no
  sparkles, stars, lightning or robots. Every icon names a real thing (folder, link, queue).
- A file type is the same pictogram as its category in the sidebar, on a small square sign. Only
  programs and shortcuts keep their own Windows icon.
- Icon-only buttons always have a name (hover text and the screen reader label).
- A bin takes something off the list. A page with a cross deletes the file too.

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
- A task group's mark is an interchange (a ring with a dot, in the state's colour). Open, a
  branch leaves the line there in an S curve, carries smaller marks for its files and ends in a
  buffer stop. A closed group's bar has one stretch per file, as wide as that file is large.

## Motion and its purpose

Each of these has a reason. Anything new needs one too, and stops when Reduce motion is on.

| Motion | Why |
|---|---|
| Streaks behind the logo | Shows that something is downloading, and how fast |
| Direction chevrons running along a progress bar, faster with the speed | Separates "running" from "paused at the same %", and fast from slow |
| Ring pulsing from a live stop (parts map, speed graph), one rhythm everywhere | Shows which parts are at work |
| A finished bar fills, sends out one outline and fades | The moment of arrival, then the room is given back |
| A new tick and stop growing out of the parts map | Shows where a part was split |
| The logo's arrow dropping into its platform every few seconds (empty list; wordmark and About while something downloads) | Says what the empty space is for; says a download is arriving |
| A signal crossing an empty line to a hollow far station and back, its tail leaving and entering the stations; it morphs into the bar when the answer comes (stations close, line thickens). No bar changes state in one frame | Connecting: the server has been asked and hasn't answered |
| Words, marks and buttons that change with a download's state cross-fade: the old leaves, then the new arrives. A button eases to its new width | The same thing in a new state, not a swapped screen |
| A short stretch sliding along a bar, or a stop between two stations | Work with nothing to measure: size unknown, link being checked |
| A stop riding down into the icon (drag over the window) | Shows where a download will go |
| Dialog grows from where it was opened, and fades | Shows what opened it; closing returns it there |
| New download flies from the button to its row | Shows where it went in a long list |
| Removed rows fly to the bin, rows glide on sort or filter | Keeps your place; shows what changed |
| Toast slides in from the corner | Draws the eye once, then stays still |
| Checksum mark stamps in | Confirms a result that arrived later |
| A line runs up the trail (a download over 1 GB or a whole queue done; off in Settings) | A rare finish worth noticing |
| Status pill dot pulses while downloading | Live state at a glance |
| Scroll arrow bobs | Says there's more below |
| Green ring from the logo when everything finished | Tells you it's done without a notification |
| "New best" chip: one light sweep | Marks a record speed when it happens |
| Line change (theme or accent): the wordmark's stripe runs along the foot of the top bar, a station at its head, and its tail follows it in. In a dialog the station travels the header stripe instead | Shows the new colour arriving, in the app's own line language |
| Play and pause morph; icons react a little to hover | The control's state changes in place |
| A group opens like a drawer: its files slide out from under its row while the branch draws down with the buffer stop on its tip; the list scrolls along if the files would be out of sight | Shows where the files come from and where they go back to |

Not used: bounce or overshoot on things that just appear, motion stacked for its own sake
(fade + slide + scale + bounce together), and motion while idle (the empty list's arrow is the one
exception: it rests most of each turn, and there is nothing else on screen to compete with).

## Keyboard and screen readers

- Everything works from the keyboard: Tab order follows the layout, Enter or Space presses,
  Escape closes dialogs and menus, arrows move in lists.
- A focus ring (2 px, `accent_text`) shows only during keyboard use.
- Toasts can be reached with Shift+Tab; a focused toast doesn't time out.
- Every control has an accessible name; toasts are live regions (errors assertive).

## Phone

The Android app (`android/`) follows this document with the desktop's Graphite and Daylight
palettes and Overpass.

- The header stays dark in both themes, with the same wordmark; its arrow runs only while
  something downloads.
- The trail, its marks, the bars and the parts map keep their desktop meanings and motion.
- What opens from the list is a sheet from the bottom, fully open, so no action sits below the
  edge of the screen. It is the desktop's dialog: station-sign header, route stripe, 6 px top
  corners, no drag handle.
- Buttons, switches, choices, text boxes, file signs and icons are the desktop's, at touch
  sizes (48 dp). A press darkens or shades in place; no ripple and no bounce.
- A value that animates is read where it is drawn, or in a composable of its own, so a moving
  number or bar never composes the list again.
- A kept list, shown while the PC is away, is faded and says when it was last seen. Nothing on
  it moves.
- Animations follow the phone's animator duration setting, and stop when it is off.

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
