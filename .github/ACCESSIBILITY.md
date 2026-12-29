# Accessibility

The aim is that everything in Downtrail can be used from the keyboard, read without straining and used with motion turned off. It has not been audited against WCAG or another standard.

## Supported environments

- Windows app on x64 and ARM64, with Narrator or NVDA
- Browser extension for Chrome, Edge and Firefox
- Android remote on Android 8 or later

## What is supported

**Windows app**

- Everything works from the keyboard. A focus ring shows during keyboard use.
- The list, toolbar, sidebar, status bar, details panel, dialogs and settings have names and states for Narrator and NVDA. Notifications are read aloud.
- Body text has at least 7:1 contrast, secondary text 5.5:1 and faint text 4.5:1. Tests check this in every theme. There is a High contrast theme.
- `Ctrl +` and `Ctrl −` change the interface size.
- **Reduce motion** turns animation off, and is on by itself when Windows animation effects are off.
- A download's state differs in shape as well as colour.

**Browser extension:** follows the browser's light or dark setting and its reduced motion setting.

**Android app:** animations follow the phone's animator duration setting and stop when it is off.

## Known limitations

- The Windows app draws its own interface, so it does not pick up Windows contrast themes. Use the High contrast theme instead.
- The Android app has had little testing with TalkBack, and some controls may be read poorly.
- Screen reader support is not tested with every release.

## Report a barrier

[Open an issue](https://github.com/smirsyad/downtrail/issues/new/choose) and say what you were trying to do, what happened, and which assistive technology and version you use. A barrier that stops you from doing something is treated as a bug.
