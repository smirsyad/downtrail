# Contributing to Downtrail

Bug reports, fixes, translations and ideas are welcome. Downtrail is maintained by one person, so replies can take a few days.

## Report a bug or suggest a feature

[Open an issue](https://github.com/smirsyad/downtrail/issues/new/choose) and pick a form. For a failed download, right-click it in the app, choose **Copy problem report** and paste the result into the issue.

Security problems go through the [private form](SECURITY.md), not a public issue.

## Before writing code

Open an issue first for anything bigger than a small fix, so you don't build something that won't be merged. Torrents and RSS feeds are not planned.

## Build and test

**Windows app** (Rust, stable toolchain):

```sh
cargo run --release
node scripts/check.js   # cargo test plus the extension and translation checks
```

Setup for the GNU toolchain, ARM64 and the installer is in [docs/development.md](../docs/development.md).

To try a change next to an installed Downtrail without touching its data, set `BYTERUSH_DATA_DIR` to an empty folder before starting your build.

**Browser extension:** load the `extension/` folder as an unpacked extension (Chrome, Edge) or a temporary add-on (Firefox).

**Android app:** needs a JDK and the Android SDK.

```sh
cd android
./gradlew testDebugUnitTest assembleDebug
```

## What a change should follow

- [DESIGN.md](../DESIGN.md) sets how the interface looks, moves and reads. Contrast is checked by tests.
- New interface text goes in [locales/en.json](../locales/en.json) and every other language file. A test fails if a key is missing.
- Controls work from the keyboard and have a name for screen readers.
- Add a test when you fix a bug that a test can catch.
- Add a line under **Unreleased** in [CHANGELOG.md](../CHANGELOG.md), under New, Changed or Fixed. Android changes have their own section.

## Pull requests

Keep each one to a single change and branch from `main`. Say how you tested it, and include a screenshot or short clip if the interface changed.

By contributing you agree that your work is released under the [MIT license](../LICENSE) and that you will follow the [code of conduct](CODE_OF_CONDUCT.md).
