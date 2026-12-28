# Development

[← README](../README.md)

## Building

```sh
cargo run --release
cargo test
node scripts/check.js   # everything: cargo test plus the extension and translation checks
```

With the default MSVC toolchain (Visual Studio Build Tools installed), no extra setup is needed. With the `x86_64-pc-windows-gnu` toolchain, install MinGW-w64 (for example `winget install BrechtSanders.WinLibs.POSIX.MSVCRT`), copy [.cargo/config.example.toml](../.cargo/config.example.toml) to `.cargo/config.toml` and fill in its paths.

App data (download list, queues, settings) is saved in `%APPDATA%\Downtrail\Downtrail\data\state.json` (or `data\` beside the exe in portable mode). While downloads run, their progress goes to a small `progress.json` next to it every 15 s, so the whole history isn't rewritten each time.

### Installer

```powershell
winget install JRSoftware.InnoSetup   # once; needs Inno Setup 6.7 or later
scripts\build-installer.ps1           # builds the release exe, then dist\Downtrail-<version>-setup-x64.exe
                                      # and the portable dist\Downtrail-<version>-windows-x64.zip
scripts\build-installer.ps1 -Arch arm64   # the same pair for ARM64
```

For ARM64, run `rustup target add aarch64-pc-windows-gnullvm`, unpack [llvm-mingw](https://github.com/mstorsjo/llvm-mingw/releases) and fill in the ARM64 section of `.cargo/config.toml` (see the example file).

The installer ([installer/downtrail.iss](../installer/downtrail.iss)):

- installs for the current user without an admin prompt (`%LOCALAPPDATA%\Programs\Downtrail`), or for all users in Program Files if you choose that;
- adds a Start menu shortcut (and optionally a desktop one) carrying the app's notification ID, so Windows notifications and taskbar grouping work;
- has 8 languages and follows Windows' light or dark mode;
- asks a running Downtrail to save and quit before an upgrade or uninstall;
- on uninstall, asks whether to also delete the download list and settings (downloaded files are never touched).

Silent install: `Downtrail-<version>-setup-x64.exe /VERYSILENT /CURRENTUSER`. The installer and the portable zip ship [THIRD-PARTY-LICENSES.txt](../THIRD-PARTY-LICENSES.txt) (opened from Settings → About); regenerate it with `python scripts/gen-third-party-licenses.py` when dependencies change. The wizard artwork is rendered from the logo by `scripts\render-installer-art.ps1`.

### Code signing

Releases are not signed yet. This is the setup for SignPath Foundation's free signing ([conditions](https://signpath.org/terms)).

1. Turn on two-factor authentication for GitHub (and later SignPath), then [apply](https://signpath.org/apply).
2. Once accepted, create the SignPath project `downtrail` with the signing policy `release-signing` and the artifact configurations `exe` and `installer` from [.signpath/artifact-configurations](../.signpath/artifact-configurations). Add the GitHub.com trusted build system to it.
3. In the GitHub repository, add the secret `SIGNPATH_API_TOKEN` and the variable `SIGNPATH_ORGANIZATION_ID`.
4. Run the **Signed release** workflow and approve both signing requests in SignPath. Download its `downtrail-<version>-signed` artifact and release those files.
5. Keep a "Code signing policy" link in the release notes, and take "not signed yet" out of the README.

The workflow signs the x64 program and installer. The uninstaller Inno Setup writes and the ARM64 builds stay unsigned.

## Code layout

```
assets/            logo (SVG source, window PNG, .exe ICO)
build.rs           embeds the icon and version info into the .exe
examples/
  gen_icons.rs     renders the SVG into every icon size
extension/         browser extension (manifest, background, popup, options, icons)
installer/         Inno Setup script, wizard artwork, Indonesian and Chinese installer translations
docs/              GitHub Pages site (privacy policy) and README screenshots
locales/           UI text, one JSON file per language
scripts/           installer, extension packaging, store art and third-party license scripts
store/             browser store listing, privacy policy, store images
winget/            winget package manifests
src/
  main.rs          start-up: renderer choice and fallback, single instance, command-line links
  engine.rs        download engine: segments, splitting, scheduling, retries, limiters, queues,
                   network/disk/power guards, updates, persistence, export/import, per-download log
  engine_tests.rs  end-to-end tests against a local HTTP server
  integration.rs   localhost endpoint used by the extension and the command line
  checksum.rs      finding a download's published checksum (headers, checksum files, GitHub)
  ftp.rs           minimal FTP client for downloads (login, size, resume, passive data)
  logins.rs        saved site logins (Windows Credential Manager)
  model.rs         records, segments, queues, settings, categories, site rules
  dropzone.rs      links from dropped files, .url shortcuts and text
  notify.rs        Windows notifications
  autostart.rs     Start with Windows (per-user Run entry)
  win32.rs         Windows calls: tray window, taskbar progress and buttons, jump list, file icons,
                   disk space, metered/battery state
  i18n.rs          languages and translation lookup
  perf.rs          BYTERUSH_PERF timing log
  util.rs          formatting, file names, positional writes
  ui/              animation system, theme, widgets, list, sidebar, details panel, dialogs, toasts, tray
```

## Packaging for the stores

```powershell
powershell -ExecutionPolicy Bypass -File scripts\package-extension.ps1
```

This writes two zips to `dist\`, each with the manifest its store expects:

| File | Upload to | Manifest differences |
|---|---|---|
| `downtrail-extension-chrome-<version>.zip` | Chrome Web Store, Microsoft Edge Add-ons | `background.service_worker` only; Firefox keys removed |
| `downtrail-extension-firefox-<version>.zip` | addons.mozilla.org | `background.scripts`, add-on id, `data_collection_permissions: none` |

Bump `version` in `extension/manifest.json` before each upload; the stores reject a version they have already seen.

## Store listing

[store/](../store) holds everything for submission: [listing text, permission justifications and data-use answers](../store/listing.md), the [privacy policy](../store/privacy-policy.md) (plus a hostable [HTML version](../store/privacy-policy.html)), and the images in `store/assets` (five 1280×800 screenshots, 440×280 and 1400×560 promo tiles, and store icons). The images are built from `store/src/*.html` with `scripts\render-store-assets.ps1`.

<a id="performance"></a>
## Performance

Downtrail is built to stay fast with a long history. Measured with a simulated 6–12 months of heavy use (10,000 and 30,000 downloads, with event logs for the unfinished ones) on Windows 11, after 0.2.8:

| | 10,000 downloads | 30,000 downloads |
|---|---|---|
| Startup to window | ~0.3 s | ~0.3–1.0 s |
| App work per frame | 0.7–1.1 ms | 0.9–1.5 ms |
| CPU while idle (focused / minimized) | ~0–1% / 0% | ~0–1% / 0% |
| CPU with 3 active downloads (focused / background) | ~22–25% / ~7% of one core | ~25% / ~6% |
| State file / save time | 3.9 MB / 18 ms | 11.8 MB / 49 ms |

How:
- **Incremental rows:** the list keeps a cache of display rows and only re-reads downloads that are running or changed ([src/ui/rows.rs](../src/ui/rows.rs)); one app-wide change counter tells it when nothing changed, so a long history costs nothing per frame. Filtering, sorting and sidebar counts are recomputed only when something they depend on changes, and only on-screen rows are animated.
- **Frame pacing:** redraws are continuous only while something moves, capped at 60 fps when focused and 30 fps in the background. A minimized window, or one in the tray, renders nothing at all; downloads continue and the window catches up when restored (measured 0.3% CPU in the tray with a download running).
- **Tray without busy-waiting:** “minimize to tray” minimizes the window and removes its taskbar button, rather than hiding it. eframe busy-waits at 100% CPU for redraws Windows never sends to hidden windows.
- **Renderer:** wgpu with Vulkan when a GPU supports it, otherwise Direct3D 12 (including WARP, Windows' software renderer, on PCs and VMs without a usable GPU), and OpenGL last. Windows OpenGL drivers busy-wait for the display (measured about 100% vs 22% of a core at 120 fps), so it is only the fallback. If a renderer fails to start, Downtrail relaunches itself with the next one. On laptops with two graphics chips it asks for the integrated one, so the dedicated GPU can stay asleep.
- **Memory:** about 200 MB with the window open (Task Manager; about 260 MB with 30,000 downloads) and 2–20 MB when minimized or in the tray, where its idle memory is handed back to Windows. Fonts are read from disk as needed instead of copied into memory.
- **Disk writes:** each connection buffers up to 256 KB and flushes at least every 150 ms, off the async threads, so many fast connections don't turn into thousands of tiny writes.
- **Saving:** finished downloads drop their per-connection part map, the state file is compact JSON, and saves run off the async threads. Progress of running downloads is saved every 15 s so a crash loses little.

Diagnostics (environment variables):
- `BYTERUSH_PERF=<file>` appends per-section timings (avg, p95, max) and repaint causes to `<file>` every 5 s.
- `BYTERUSH_RENDERER=glow|vulkan|dx12` forces a renderer; `BYTERUSH_SOFTWARE=1` uses Windows' software renderer.
- `BYTERUSH_DATA_DIR=<folder>` runs an isolated copy with its data in that folder, next to an installed Downtrail without touching it (no single-instance hand-over, no Start with Windows changes). Handy for testing and measuring.
- With `BYTERUSH_PERF` set, the log also records start-up steps, the time between frames (`ui.frame_gap`) and late frames ("hitch").
- `BYTERUSH_BENCH_STATE=<state.json> cargo test --release bench_history -- --ignored --nocapture` measures load and save time for a given history.

## Languages

UI text lives in [locales/](../locales), one JSON file per language, embedded at build time. To add a language:

1. Copy `locales/en.json` to `locales/<code>.json` and translate the values. Keep every `{placeholder}`.
2. Add a variant to `Language` in [src/i18n.rs](../src/i18n.rs) (`ALL`, `native_name`, `source` and `detect`).
3. Run `cargo test`. A test fails if any key is missing, extra, empty, or has different placeholders than English.

Chinese and Japanese use Windows’ own fonts (Microsoft YaHei, Yu Gothic) as fallbacks, so file names in those scripts render in every language.

## Brand

The logo is a download arrow falling fast, with speed streaks, landing on a tray, on a violet → blue → cyan gradient (`#8B5CFF → #5B7CFF → #17C3F2`).

- Source: [assets/icon.svg](../assets/icon.svg)
- Inside the app it shows the icon artwork at rest, and while downloads run it crossfades to a vector drawing ([src/ui/widgets.rs](../src/ui/widgets.rs) `paint_logo`) whose streaks stream downward. While downloading, a warp starfield runs behind the logo and wordmark: stars fly out of the arrow, faster with the speed, more of them with more connections.
- The wordmark is "Down" in the text colour and "trail" in the accent colour, so it follows the accent chosen in Settings; the logo is the one place with the brand gradient.
- Elsewhere the interface stays calm: sidebar icons are monochrome (the accent marks the selected one), and colour is kept for state: progress, the live dot, status badges.
- The default accent colour is "Downtrail" indigo (`#6270FF`).

To regenerate every icon (window, `.exe`, extension) after editing the SVG:

```sh
cargo run --example gen_icons --features icons
```
