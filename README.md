<p align="center"><b>English</b> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.es.md">Español</a> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a></p>

<p align="center"><img src="assets/icon-256.png" width="112" alt="Downtrail logo"></p>

<h1 align="center">Downtrail</h1>
<p align="center">A fast multi-connection download manager for the desktop, with an animated interface and a companion browser extension.</p>

Downtrail is written in Rust. Its feature set follows [AB Download Manager](https://github.com/amir1376/ab-download-manager), with its own design. Built with **egui/eframe** (GUI) and **tokio** + **reqwest** (networking, rustls TLS).

Downtrail was called **ByteRush** until version 0.3.0; updating keeps your download list and settings.

## Download

Downtrail 0.4.0 for Windows 10 and 11 (x64).

<table>
  <tr>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/Downtrail-0.4.0-setup-x64.exe"><img src="assets/readme/installer.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/Downtrail-0.4.0-setup-x64.exe">Installer</a></b><br>
      <sub>7.8 MB. Adds Downtrail to the Start menu and Send to. Updates itself from Settings → About.</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/Downtrail-0.4.0-windows-x64.zip"><img src="assets/readme/portable.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/Downtrail-0.4.0-windows-x64.zip">Portable zip</a></b><br>
      <sub>8.2 MB. No setup: unzip and run Downtrail.exe. For a USB stick, add an empty file named <code>portable</code> next to it.</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://addons.mozilla.org/firefox/addon/downtrail/"><img src="assets/readme/browser-extension.svg" width="64" alt=""></a><br>
      <b><a href="https://addons.mozilla.org/firefox/addon/downtrail/">Firefox add-on</a></b><br>
      <sub>From Firefox Add-ons. For Chrome, Edge and other Chromium browsers, get the <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/downtrail-extension-chrome-0.1.10.zip">extension zip</a> (<a href="#install-unpacked">how to install</a>).</sub>
    </td>
  </tr>
</table>

Already installed? Settings → About → **Update now** installs the latest version in place. Older versions and checksums are on the [releases page](https://github.com/smirsyad/downtrail/releases).

## Highlights

<p align="center"><a href="docs/video/downtrail-highlights.mp4"><img src="docs/video/preview.webp" alt="A 60-second tour of Downtrail: several connections per file, one connection against eight, the connection details panel, starting a download now or at a set time, queues and the scheduler, switching themes, download usage, and CPU and memory use." width="800"></a></p>
<p align="center"><a href="docs/video/downtrail-highlights.mp4">Watch with sound (MP4, 60 s)</a></p>

## Screenshots

<p align="center"><img src="docs/screenshots/main-dark.png" alt="Downtrail main window in the dark Graphite theme: three downloads running at about 7.8 MB/s each under a 23.4 MB/s limit, with warp streaks behind the logo and the line under it naming the download that finishes next. The list shows a failed download in plain words (the file isn't on the server any more), a paused one, one waiting for the Night downloads queue (Starts 02:00) and finished ones. The sidebar has the library, categories, tags (personal, work), a saved view (Big files), and the usage card at the bottom (today's amount and the week's bars); the top bar has a button for the keyboard shortcuts; the details panel shows the selected video's live speed graph with its peak and its 8 connections." width="100%"></p>

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/new-download.png" alt="New download dialog: Downtrail checked the link (3.19 GB, resumable, multi-connection), with a When it finishes choice, the file name, an optional checksum, the folder, the number of connections and a queue for Add to queue."></td>
    <td width="50%"><img src="docs/screenshots/context-menu.png" alt="Right-click menu on a finished download, each item with a drawn icon: open file, show in folder, show log, download again, move to queue, tags, speed limit, copy link, remove, delete with file in red, and keyboard shortcuts, with their keys. Items that can't apply to a finished file are left out."></td>
  </tr>
  <tr>
    <td align="center">Links are checked before you start; choose what happens when it finishes</td>
    <td align="center">Right-click for every action, including tags and a speed limit per download</td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/screenshots/usage.png" alt="Download usage, last 30 days: today 4.80 GB, this month 11.5 GB, a daily average and the 30-day total, a bar per day, and below it the top sites with their average speed, file types, and busiest hours (most between 20:00 and 21:00)."></td>
    <td width="50%"><img src="docs/screenshots/settings.png" alt="Settings with tabs for General, Network, Appearance, Integration, Rules and About, each with an icon. The General tab is grouped under headings: App, with the language, what closing the window does, and switches for starting with Windows and offering copied links, then Saving files; a round arrow at the bottom shows there's more below."></td>
  </tr>
  <tr>
    <td align="center">How much you downloaded, from where, of what, and when</td>
    <td align="center">Resumes after the network drops and retries failed downloads; site rules have their own tab</td>
  </tr>
  <tr>
    <td colspan="2"><img src="docs/screenshots/main-light.png" alt="Main window in the light Daylight theme: three downloads running at about 7.8 MB/s each; the details panel shows the selected ISO at 16% with its speed graph and connection map."></td>
  </tr>
  <tr>
    <td colspan="2" align="center">8 themes, light and dark; here Daylight</td>
  </tr>
</table>

## Brand

The logo is a download arrow falling fast, with speed streaks, landing on a tray, on a violet → blue → cyan gradient (`#8B5CFF → #5B7CFF → #17C3F2`).

- Source: [assets/icon.svg](assets/icon.svg)
- Inside the app it shows the icon artwork at rest, and while downloads run it crossfades to a vector drawing ([src/ui/widgets.rs](src/ui/widgets.rs) `paint_logo`) whose streaks stream downward. While downloading, a warp starfield runs behind the logo and wordmark: stars fly out of the arrow, faster with the speed, more of them with more connections.
- The wordmark is "Down" in the text colour and "trail" in the accent colour, so it follows the accent chosen in Settings; the logo is the one place with the brand gradient.
- Elsewhere the interface stays calm: sidebar icons are monochrome (the accent marks the selected one), and colour is kept for state: progress, the live dot, status badges.
- The default accent colour is "Downtrail" indigo (`#6270FF`).

To regenerate every icon (window, `.exe`, extension) after editing the SVG:

```sh
cargo run --example gen_icons --features icons
```

## Features

| Area | What it does |
|---|---|
| **Downloading** | |
| Multi-connection downloads | Splits a file into up to 32 parts downloaded in parallel over separate HTTP/1.1 connections (HTTP/2 would squeeze them into one), written straight to their offsets in a pre-sized sparse file, so starting a large download doesn't wait for the disk |
| Dynamic segment splitting | When a connection finishes, it takes over half of the largest remaining part, so no connection sits idle near the end |
| Rate-limit aware | On `429`/`503` the app reduces its connection count instead of failing; the refused part is picked up by a free connection |
| Pause / resume | Progress is saved per part; resuming continues where each part stopped, even after restarting the app. If the server's file changed in the meantime, the download starts over instead of mixing two versions |
| Retries | Exponential backoff per connection; a connection that keeps making progress resets its retry count |
| Resume when the connection is back | Downloads that stopped because the network went away continue on their own once it returns (on by default) |
| Retry failed downloads | A download stopped by a server error (5xx, rate limited) tries again after 2, 5 and 10 minutes, up to 3 times, even across a restart (on by default). The list says when, and the status bar counts them |
| Disk-full guard | When a drive gets down to its last 300 MB, downloads pause with a notification instead of failing halfway |
| Metered connections and battery | Settings → General: keep going, slow down to 1 MB/s, or pause; paused downloads continue once you're back on unmetered Wi-Fi or plugged in. The status bar shows when this is in effect |
| Keep the PC awake | While a download runs, Windows doesn't go to sleep on its own; the screen still turns off (Settings → General, on by default) |
| Servers without range support | Detected automatically; falls back to a single stream |
| FTP | `ftp://` links (anonymous, or with a login in the link): size and resume are checked first, and the file comes over several connections when the server allows it |
| Browser sessions | Downloads sent from the extension use the page's cookies, referrer and user agent; if a server rejects the browser headers, the app retries with only the cookie |
| **Control** | |
| Speed limits | A global limit (click the speed in the status bar, or Settings → Network), a limit for set hours and days (for example while you work; Settings → Network), a limit per queue, shared by its running downloads (Queues; the status bar shows when it applies), and a limit per download (right-click → Speed limit) |
| Queues and scheduler | Any number of queues, each with a "downloads at once" limit, start/stop times and weekdays |
| Start at a time | One download can wait for its own time of day (New download → At a time); a time missed while the PC was off starts at the next launch |
| After a failure | Retry every failed download at once from the status bar or Ctrl+K |
| Open with… | Right-click a finished file to open it with another program, through Windows' own chooser |
| When downloads finish | Tray menu: do nothing, sleep or shut down once everything is done. A queue can do the same when it finishes (Queues → When it finishes) |
| Existing files | Keep both (the new one is renamed) or replace; set per download in the New download dialog, with a default in Settings → General |
| Site rules and logins | Settings → Rules: a website's own folder, connections, speed limit and queue, used by the New download dialog (which says when a rule applies). A rule can hold a login for sites and FTP servers that need one; the password is kept in Windows Credential Manager and only sent to that site |
| Deleting | "Delete with file" moves files to the Recycle Bin (Settings → General can delete for good instead); removing from the list has Undo |
| Checksums | Downtrail finds the checksum a download's site publishes (server headers, `SHA256SUMS`-style files next to the download, GitHub's per-asset SHA-256, or the hash the download page shows next to the link, read by the browser extension) or takes one you paste, and checks the finished file against it. The list, the details panel and a notification show the result and where the checksum came from; a mismatch offers to download again or delete the file; right-click to check a file again or copy its checksum. Switchable in Settings → General |
| Virus scan | Optional: Microsoft Defender scans each finished file and Downtrail warns you if it finds a threat. The scan runs on your PC |
| Mark of the Web | Finished files are marked as coming from the internet, as browsers do, so SmartScreen and Office's Protected View check them before they run or open. Files unpacked from a marked archive get the mark too |
| Unpack archives | Optional (Settings → General): a finished `.zip`, `.7z`, `.rar`, `.tar` or `.tar.gz` is unpacked into a folder named after it, and optionally deleted afterwards; an archive whose checksum doesn't match isn't unpacked, and nothing is written outside the new folder |
| **Adding downloads** | |
| File info probing | The New download dialog fetches name, size and resume support before you start, warns about duplicates, and says when a link opens a web page (a sign-in or "click here to download" page) instead of a file |
| Share links | Google Drive links to large files get the file past Drive's virus-scan warning page (and say so in plain words when Drive refuses); Dropbox, SharePoint and OneDrive for work share links download the file instead of the preview page |
| Batch add | Paste many links at once, drop links or link files on the window, or let Downtrail offer links you copy in other apps. Several links show as a list to tick, with each file's size as the server answers, a filter box, filters by type, Select all and Select none, and links you already have marked "Added before" |
| Links from a range | `photo[001-120].jpg` (or `[a-z]`) becomes every link in the range, counted in the dialog (up to 1,000 at once) |
| Name templates | Settings → General: name downloads you don't name yourself from `{name}`, `{ext}`, `{date}`, `{site}` and `{n}`, previewed in the dialog |
| When it finishes | Per download: open it, show it in its folder, or run your own command (`{file}`, `{folder}`, `{name}`; only if you allow commands in Settings) |
| Command line and Send to | `Downtrail.exe --add <link>`, link lists and `.url` shortcuts, and Explorer's **Send to → Downtrail** (see [Using the app](#using-the-app)) |
| Categories | Compressed, Documents, Music, Programs, Video, Images, Other, plus your own (a name, its file types and a folder); optionally saves each type into its own subfolder of the download folder, with folder names you can change (Settings → General) |
| **Video** | |
| Streams (HLS and DASH) | A link to an `.m3u8` or `.mpd` playlist is downloaded by Downtrail itself, with its own connections, speed limits, pause and resume: pick a quality and the pieces are fetched several at a time and written in order. Encrypted (AES-128) and fMP4 streams work. HLS pieces come out as one `.ts` file; a separate sound track is joined by the video pack's ffmpeg. A live stream or a protected one (DRM) is refused in plain words. It needs nothing extra, and the browser extension lists a page's streams in its popup |
| Video sites (video pack) | Optional and off by default (Settings → Video). Turning it on lists what will be fetched, then downloads [yt-dlp](https://github.com/yt-dlp/yt-dlp), an LGPL build of [ffmpeg](https://github.com/BtbN/FFmpeg-Builds) and [Deno](https://github.com/denoland/deno) (about 150 MB), each checked against the SHA-256 its release publishes; programs already on your PC can be used instead. Paste a YouTube, Vimeo or other video page link and New download shows the title, length and a quality list with sizes (MP4 preferred); the video becomes a normal row with progress, pause, resume, queues, the scheduler, speed limits and "When it finishes". Playlists and channels open as a list to tick, 200 at a time with **Load 200 more**. With the pack off, nothing is downloaded and a video site's link gets one quiet line saying so. The programs run on their own, without a console window, and stop when Downtrail does. Switching the pack off keeps them until you choose **Remove downloaded programs** |
| Limits | DRM-protected services (Netflix, Disney+, Spotify and the like) can't be downloaded, and live streams aren't supported. Follow the site's terms and the law where you live |
| **Living with it** | |
| The list | Sorted by date added, downloads are grouped under Today, Yesterday, Earlier this week and Older (click a heading to fold it). Finished files show Windows' own icon for them, search highlights the match, and selecting several rows brings up a bar with their total size and actions for all of them |
| Usage page | Click the usage card at the bottom of the sidebar, or find it with Ctrl+K: how much you downloaded over the last 7 days, 30 days or 12 months, the top sites (with their average speed), file types and busiest hours. Counted on your PC only |
| Details panel | Opens under the list for the selected download (`Ctrl+D` shows or hides it; drag its edge to resize), with its size and progress or finish time beside the status. **Info** (speed graph with its peak, sizes, time left or when it finished, connection map), **Connections** (each part's range, progress and state) and **Log** (what happened to the download: retries, throttling, checksum and scan results; unfinished downloads keep their last 50 lines across restarts). Long links and paths are shortened in the middle so the file name stays visible. Failure notifications and the right-click menu have **Show log** |
| Sidebar | Library, categories and queues, each with its count (zero counts fade). Tags and saved views get their own sections. Queues say what they're doing ("Running · 2 of 3", "Starts 02:00", a limit); drag downloads onto one to move them there; **+** makes a new queue. A ring around *Downloading* fills with the overall progress. Arrow keys move between items, `Enter` opens one |
| Top bar | Add, resume / pause / remove (with nothing selected: **Resume all** and **Pause all**), the current queue by name, search with a match count ("3 of 120"), filters, the details panel toggle, Queues (`Ctrl+Q`) and Settings |
| Tags | Tag downloads ("work", "course") from the right-click menu; tags show in the sidebar and the details panel, and search finds them (`#work` for the tag only) |
| Filters and views | The funnel next to the search box filters by size, date added and site, combined with the sidebar and search; **Save view** keeps the combination in the sidebar under a name |
| Command palette | **Ctrl+K**: type part of a command, a place (queue, category, tag, view), a theme or a file name and press Enter |
| Status bar | Total speed and limit (click to change; a timed limit says until when), active, queued and finished counts (click to filter the list), time left, the next scheduled queue, free disk space (click to open the folder) and the browser integration state |
| Export and import | Settings → General: your download list, queues and settings in one file, as a backup or to move to another PC |
| Themes | 8 themes (Graphite, Midnight, Abyss, Ember, Daylight, Paper, Frost, High contrast) plus *Follow system*, and six accent colours; switching cross-fades the whole UI. `Ctrl +` / `Ctrl −` change the interface size |
| Languages | English, Bahasa Indonesia, Español, Deutsch, Français, 简体中文, 日本語; follows the system language by default |
| System tray | Closing the window asks once whether to minimize to the tray (downloads keep running, browser links still arrive) or quit; the choice is remembered and can be changed in Settings → General. The tray menu has pause/resume all, recent downloads and *When downloads finish*, and the taskbar button shows overall progress and how many downloads are running. Its preview has **Pause all** / **Resume all** buttons, and right-clicking it offers New download, Download the copied link and Open downloads folder |
| Start with Windows | Optional (Settings → General): Downtrail opens when you sign in, by default straight into the tray (*Start minimized*). Uses the per-user Run entry, so it also appears in Task Manager's Startup apps, and switching it off there is respected |
| Screen readers | The list, toolbar, sidebar, status bar, details panel, dialogs and settings have names and states for Narrator and NVDA, and notifications are read aloud when they appear |
| Portable mode | Put an empty file named `portable` next to `Downtrail.exe` and all data is kept in a `data` folder beside it (for USB sticks) |
| Updates | Settings → About tells you when a newer release is on GitHub (at start and once a day, switchable). **Update now** downloads the installer, checks it, installs it and restarts Downtrail; **Changelog** shows the release notes |
| Compact title bar | On by default: the OS title bar is replaced by the app’s own bar with minimize/maximize/close, drag to move, double-click to maximize and resize edges |

Motion is there to show cause and effect: stars stream behind the logo while you download, dialogs grow from where you clicked, a card flies from **Download** into the new row, removed rows fly into the bin, play and pause morph into each other, a checksum result stamps in, a new top speed gets a "New best" glint, and icons react a little to hover and clicks. Every animation goes through [src/ui/anim.rs](src/ui/anim.rs), so **Settings → Appearance → Animation speed / Reduce motion** controls all of them. Reduce motion is on by itself when animation effects are off in Windows.

## Browser extension

The [extension/](extension) folder holds a Manifest V3 extension for Chrome, Edge, Brave, Opera and other Chromium browsers. Firefox (140 or newer) uses a packaged build with background scripts instead of a service worker (see below).

What it does:

- **Captures downloads.** When you click a download link whose type is in the list (zip, exe, mp4, pdf…) or that is larger than 25 MB, the browser download is cancelled and the link opens in Downtrail's *New download* dialog, together with the page's cookies. If the app isn't running, the browser keeps the download.
- **Context menu.** *Download link with Downtrail*, *Download media with Downtrail* (images, video, audio) and *Download all links on this page…*, which sends every file link on the page to a list in Downtrail; links of types not in your list come unticked.
- **Opens the app.** Sending a link from the menu or the popup while Downtrail isn't running opens it first (the browser asks once), then hands the link over. Captured downloads never open it. Switchable in the options.
- **Start without asking.** With Settings → Integration → "Start downloads from the browser without asking" on in the app, a single link from the extension starts right away, with Undo. Off by default.
- **Popup.** Shows the connection status (with an Open Downtrail button when the app isn't running), a capture on/off switch, a button that lets just the next download stay in the browser, a box to send a link, and a button to send every downloadable link on the current page.
- **Videos and streams on this page.** The popup lists the video files the page plays (also inside embedded players) and the streams it loads in pieces (HLS and DASH), with a Download button each; Downtrail fetches streams itself. With the video pack on, **Send this page's video** sends the page's link for Downtrail to find the video. Chromium browsers hide that button on YouTube; Firefox shows it.
- **Links in a selection.** Select text that contains links, right-click and choose *Download links in selection*.
- **Checksums from the page.** When it sends a link, or all links on a page, it looks on that page for the checksum shown next to each link or on a line naming its file, and passes just those hashes along, so Downtrail can check the finished files. If it can't tell which hash belongs to a file (several next to it, or one shared by two links), that file gets none.
- **Options page.** App port, opening the app when it isn't running, file types, size threshold, a size below which files stay in the browser, excluded sites and cookie sharing.

### Install (unpacked)

**Chrome / Edge / Brave**
1. Open `chrome://extensions` (or `edge://extensions`).
2. Turn on **Developer mode**.
3. Click **Load unpacked** and choose the folder: unzip the [extension zip](https://github.com/smirsyad/downtrail/releases/download/v0.4.0/downtrail-extension-chrome-0.1.10.zip) from the release first, or use the repository's `extension` folder.
4. Pin the Downtrail icon to the toolbar.

**Firefox**

Install it from [Firefox Add-ons](https://addons.mozilla.org/firefox/addon/downtrail/). To try a build from the source instead:
1. Open `about:debugging#/runtime/this-firefox`.
2. Run `scripts\package-extension.ps1` (see [Packaging](#packaging-for-the-stores)), then click **Load Temporary Add-on…** and choose `dist\downtrail-extension-firefox-<version>.zip`.
3. Firefox asks before granting site access; allow it so the extension can reach the app and read cookies.

The extension talks to the app on `http://127.0.0.1:15160`. If you change the port in the app (Settings → Integration), change it in the extension's options too.

### Packaging for the stores

```powershell
powershell -ExecutionPolicy Bypass -File scripts\package-extension.ps1
```

This writes two zips to `dist\`, each with the manifest its store expects:

| File | Upload to | Manifest differences |
|---|---|---|
| `downtrail-extension-chrome-<version>.zip` | Chrome Web Store, Microsoft Edge Add-ons | `background.service_worker` only; Firefox keys removed |
| `downtrail-extension-firefox-<version>.zip` | addons.mozilla.org | `background.scripts`, add-on id, `data_collection_permissions: none` |

Bump `version` in `extension/manifest.json` before each upload; the stores reject a version they have already seen.

### Store listing

[store/](store) holds everything for submission: [listing text, permission justifications and data-use answers](store/listing.md), the [privacy policy](store/privacy-policy.md) (plus a hostable [HTML version](store/privacy-policy.html)), and the images in `store/assets` (five 1280×800 screenshots, 440×280 and 1400×560 promo tiles, and store icons). The images are built from `store/src/*.html` with `scripts\render-store-assets.ps1`.

### Privacy

- Links and cookies are sent only to the app on your own computer (`127.0.0.1`).
- Cookies are sent only for single-link sends, only to that link's site, and can be turned off in the options.
- From the page itself, only the checksums for the links being sent are passed on, never the page's text.
- The app removes a download's cookie from its saved state once the download finishes.
- Nothing downloads without your confirmation in the app, unless you turn on "Start downloads from the browser without asking" there; even then, only a single link sent by the extension starts by itself.
- The `downtrail:` link the extension uses to open the app carries no links or cookies; those go to `127.0.0.1` once the app answers.
- Links that a web page (not the extension) sends to the app are marked as such in New download, never start by themselves, can't bring their own cookies, and are limited to one dialog every 3 seconds per page.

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
- **Incremental rows:** the list keeps a cache of display rows and only re-reads downloads that are running or changed ([src/ui/rows.rs](src/ui/rows.rs)); one app-wide change counter tells it when nothing changed, so a long history costs nothing per frame. Filtering, sorting and sidebar counts are recomputed only when something they depend on changes, and only on-screen rows are animated.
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

UI text lives in [locales/](locales), one JSON file per language, embedded at build time. To add a language:

1. Copy `locales/en.json` to `locales/<code>.json` and translate the values. Keep every `{placeholder}`.
2. Add a variant to `Language` in [src/i18n.rs](src/i18n.rs) (`ALL`, `native_name`, `source` and `detect`).
3. Run `cargo test`. A test fails if any key is missing, extra, empty, or has different placeholders than English.

Chinese and Japanese use Windows’ own fonts (Microsoft YaHei, Yu Gothic) as fallbacks, so file names in those scripts render in every language.

## Using the app

- **Add**: `Ctrl+N`, the **Add** button, paste a link anywhere in the window (`Ctrl+V`), or drop links or link files on it
- **Start from the dialog**: `Ctrl+Enter`
- **Search**: `Ctrl+F`
- **Selection**: click, `Ctrl`+click, `Shift`+click, `Ctrl+A`; arrow keys, `Home`, `End`, `PgUp`, `PgDn` move, `Shift` + arrows extend
- **Enter** or **double-click** opens a finished file (or pauses and resumes one in progress), **Space** pauses or resumes the selection, **Ctrl+C** copies its links
- **Delete** removes the selection from the list (files stay), **Shift+Delete** deletes the files too
- **Ctrl+K** opens the command palette, **Ctrl+D** shows or hides the details panel, **Ctrl+Q** opens Queues, **Ctrl+,** opens Settings; **Ctrl +**, **Ctrl −**, **Ctrl 0** change the interface size
- **Drag** rows onto a queue in the sidebar to move them there; a finished file dragged out of the window goes to Explorer or another app
- **Right-click** a row for open, show in folder, rename or move, move to folder (several at once), show log, resume, pause, refresh link, download again, move to queue, speed limit, copy link, copy file, copy path, check file again, copy checksum and delete
- **F1** (or `?`) lists every shortcut

From the command line, or from scripts:

```sh
Downtrail.exe --add https://example.com/file.zip      # a link (repeat --add for more)
Downtrail.exe links.txt                               # every link in a text file or .url shortcut
curl -X POST http://127.0.0.1:15160/add -d '{"url":"https://example.com/file.zip"}'
```

If Downtrail is already running, the links go to it; otherwise it starts with them in the New download dialog. The installer also adds Downtrail to Explorer's **Send to** menu (select `.url` shortcuts or link lists → Send to → Downtrail).

## Building

```sh
cargo run --release
cargo test
```

With the default MSVC toolchain (Visual Studio Build Tools installed), no extra setup is needed. With the `x86_64-pc-windows-gnu` toolchain, install MinGW-w64 (for example `winget install BrechtSanders.WinLibs.POSIX.MSVCRT`), copy [.cargo/config.example.toml](.cargo/config.example.toml) to `.cargo/config.toml` and fill in its paths.

App data (download list, queues, settings) is saved in `%APPDATA%\Downtrail\Downtrail\data\state.json` (or `data\` beside the exe in portable mode). While downloads run, their progress goes to a small `progress.json` next to it every 15 s, so the whole history isn't rewritten each time.

### Installer

```powershell
winget install JRSoftware.InnoSetup   # once; needs Inno Setup 6.7 or later
scripts\build-installer.ps1           # builds the release exe, then dist\Downtrail-<version>-setup-x64.exe
```

The installer ([installer/downtrail.iss](installer/downtrail.iss)):

- installs for the current user without an admin prompt (`%LOCALAPPDATA%\Programs\Downtrail`), or for all users in Program Files if you choose that;
- adds a Start menu shortcut (and optionally a desktop one) carrying the app's notification ID, so Windows notifications and taskbar grouping work;
- has 7 languages and follows Windows' light or dark mode;
- asks a running Downtrail to save and quit before an upgrade or uninstall;
- on uninstall, asks whether to also delete the download list and settings (downloaded files are never touched).

Silent install: `Downtrail-<version>-setup-x64.exe /VERYSILENT /CURRENTUSER`. The installer and the portable zip ship [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt) (opened from Settings → About); regenerate it with `python scripts/gen-third-party-licenses.py` when dependencies change. The wizard artwork is rendered from the logo by `scripts\render-installer-art.ps1`.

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

## License

[MIT](LICENSE)
