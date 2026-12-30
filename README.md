<p align="center"><b>English</b> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.es.md">Español</a> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a></p>

<h1 align="center"><img src="assets/readme/banner.svg" width="800" alt="Downtrail"></h1>
<p align="center">A free, open source download manager for Windows 10 and 11 that verifies published checksums, and that you control from your phone without an account. Fast multi-connection downloads, HLS/DASH and video sites, a browser extension for Firefox, Chrome and Edge, and an Android remote.</p>

<p align="center"><a href="#download"><b>Download</b></a> · <a href="#your-downloads-on-your-phone"><b>Phone remote</b></a> · <a href="#highlights"><b>Highlights</b></a> · <a href="#screenshots"><b>Screenshots</b></a> · <a href="#browser-extension"><b>Browser extension</b></a> · <a href="#using-the-app"><b>Using the app</b></a></p>
<p align="center"><a href="https://smirsyad.github.io/downtrail/">Website</a> · Guides: <a href="https://smirsyad.github.io/downtrail/verify-download-checksum.html">check a download's checksum</a>, <a href="https://smirsyad.github.io/downtrail/control-downloads-from-phone.html">control downloads from your phone</a>, <a href="https://smirsyad.github.io/downtrail/idm-alternative.html">an IDM alternative</a></p>

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## Download

Downtrail 0.6.3 for Windows 10 and 11. The buttons below are for x64 PCs; for ARM64 there is an [installer](https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-setup-arm64.exe) and a [portable zip](https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-windows-arm64.zip). The ARM64 builds have not been tested on ARM hardware.

<table>
  <tr>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-setup-x64.exe"><img src="assets/readme/installer.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-setup-x64.exe">Installer</a></b><br>
      <sub>8.7 MB. Adds Downtrail to the Start menu and Send to. Updates itself from Settings → About.</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-windows-x64.zip"><img src="assets/readme/portable.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-windows-x64.zip">Portable zip</a></b><br>
      <sub>9.8 MB. No setup: unzip and run Downtrail.exe. For a USB stick, add an empty file named <code>portable</code> next to it.</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://addons.mozilla.org/firefox/addon/downtrail/"><img src="assets/readme/browser-extension.svg" width="64" alt=""></a><br>
      <b><a href="https://addons.mozilla.org/firefox/addon/downtrail/">Firefox add-on</a></b><br>
      <sub>From Firefox Add-ons. For Chrome, Edge and other Chromium browsers, get the <a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/downtrail-extension-chrome-0.1.18.zip">extension zip</a> (<a href="#install-unpacked">how to install</a>).</sub>
    </td>
  </tr>
</table>

Already installed? Settings → About → **Update now** installs the latest version in place. Older versions and checksums are on the [releases page](https://github.com/smirsyad/downtrail/releases).

With [Scoop](https://scoop.sh), which installs the portable build and updates it with `scoop update`:

```sh
scoop bucket add downtrail https://github.com/smirsyad/scoop-bucket
scoop install downtrail
```

<p align="center"><a href="docs/video/downtrail-highlights.mp4"><img src="docs/video/preview.webp" alt="A 71-second tour of Downtrail drawn like a transit map: adding a link, up to 32 connections, the list, queues, video quality and the browser extension. It also shows the checksum check and the phone remote, and ends with the proxy, sorting rules and history." width="800"></a></p>
<p align="center"><a href="docs/video/downtrail-highlights.mp4">Watch with sound (MP4, 71 s)</a></p>

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## Your downloads, on your phone

<p align="center"><img src="assets/readme/remote.svg" width="800" alt="Illustration: the same download list on a PC and on a phone, joined by an encrypted line."></p>

**Downtrail for Android**, new in 0.6.0, is a remote control for Downtrail on your PC. Files are saved on the PC, not the phone.

- **Watch it live.** Speed, time left and the parts of each file as they happen.
- **Take control.** Pause, resume, retry or remove a download from across the room. Removing from the phone never deletes a file.
- **Send a link.** Share it from your phone's browser, or any app that shares links, and the PC downloads it.
- **Tells you when it's done.** A notification when a download finishes or fails, and pause the PC or start and stop its queues.
- **Finds its way back.** If your router gives the PC a new address, the app finds it again without pairing again. A Quick Settings tile pauses the PC for an hour.
- **Stays at home.** Paired by QR code, encrypted, on your own network. No account and no server. On the PC you can set a phone to watch only.

<p align="center"><a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.2-android.apk"><b>Get the Android APK</b></a> (1.8 MB, Android 8 or newer) · <a href="#android-app">Set it up in three steps</a></p>

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## Highlights

<p align="center"><img src="assets/readme/journey.svg" width="800" alt="The stops a download passes: Queued, Connecting, Downloading, Checking, Completed."></p>

- **Fast.** Up to 32 connections per file. A connection that finishes takes over half of the largest part left, so none sits idle. Downloads resume after a restart and after the network drops.
- **Video.** HLS and DASH streams download with nothing extra. An optional video pack adds YouTube and other video sites, with qualities and sizes listed, and playlists you tick from a list.
- **Browser extension.** Chrome, Edge and Firefox send downloads with the page's cookies, list the videos and streams a page plays, and send the links in selected text.
- **Queues and scheduler.** Any number of queues with their own times, speed limits per queue or per download, a limit for set hours, and a start time for a single download.
- **Checks what it saves.** Finds the checksum a site publishes and verifies the file. Optional Microsoft Defender scan, and the Mark of the Web so SmartScreen still checks it.
- **Read at a glance.** The line down the list shows what each download is doing: checking or unpacking, waiting to retry, counting down to its start, or running out of view. Finished ones show the time taken and average speed. Short sounds tell you what happened: a download or a queue finished, one failed, a file looks unsafe; they can be turned off.
- **Fits your setup.** Sorting rules send files to folders by name, downloads can go through an HTTP or SOCKS5 proxy, and a history lets you find and fetch again what you removed. Links added together can be kept as one named group with its own row, and `ftps://` links work like `ftp://` ones, encrypted.
- **Brings your list with you.** Import from an aria2 or Motrix session file, an IDM export file, Gopeed's database, AB Download Manager's copied JSON a text file of links, or your browser's own download list. You pick what to add; finished files arrive as finished, the rest paused.
- **Keeps track.** Search finds a download by the title of the page you got it from, and can reopen that page. GitHub release files can be watched, with a message when a new version is out.
- **Phone remote.** Downtrail for Android shows the PC's downloads live, pauses and resumes them, and sends links to the PC over your own network.

Every feature is listed in [Features](docs/features.md).

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## Screenshots

<p align="center"><img src="docs/screenshots/main-dark.png" alt="Downtrail main window in the dark Graphite theme. Downloads sit on a timeline grouped into Up next, Now and Today: one waiting for the Night downloads queue, three running at about 7.7 MB/s each under a 23.4 MB/s limit, one failed with its reason in plain words (the file isn't on the server any more), one paused and finished ones. The sidebar has the library, categories, tags, a saved view, the two queues and the usage card. The details panel shows the selected video's link, folder, connections, live speed graph with its peak and limit, and a bar of its parts." width="100%"></p>

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/new-download.png" alt="New download dialog: Downtrail checked the link (3.19 GB, resumable, multi-connection), with the file name, the folder and More options, which holds the number of connections, the start time and the queue."></td>
    <td width="50%"><img src="docs/screenshots/context-menu.png" alt="Right-click menu on a finished download, each item with a drawn icon: open, open with, show in folder, rename or move, download again, tags, copy, show log, remove, and delete with file in red."></td>
  </tr>
  <tr>
    <td align="center">Links are checked before you start; choose what happens when it finishes</td>
    <td align="center">Right-click for what applies to that download, with the copy actions in one place</td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/screenshots/usage.png" alt="Download usage, last 30 days: today 2.85 GB, this month 21.7 GB, a daily average and the 30-day total, a bar per day, and below it the top sites, file types and busiest hours (most between 17:00 and 18:00)."></td>
    <td width="50%"><img src="docs/screenshots/settings.png" alt="Settings with a search box and its pages listed as stops down the left side; the General page is open."></td>
  </tr>
  <tr>
    <td align="center">How much you downloaded, from where, of what, and when</td>
    <td align="center">Every settings page is a stop down the side, and search finds any option</td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/screenshots/proxy.png" alt="Network settings: the proxy choice as three stops on a line (same as Windows, no proxy, set by hand), with the proxy address, the optional login and the sites that skip the proxy."></td>
    <td width="50%"><img src="docs/screenshots/sorting-rules.png" alt="Rules settings: three sorting rules, each a file name pattern and the folder matching files go to."></td>
  </tr>
  <tr>
    <td align="center">An HTTP or SOCKS5 proxy, with sites that go around it</td>
    <td align="center">Sorting rules send files to folders by name</td>
  </tr>
  <tr>
    <td colspan="2"><img src="docs/screenshots/history.png" alt="History window: removed downloads with their site, removal date and size, each with a Download again button, a search box and Clear history."></td>
  </tr>
  <tr>
    <td colspan="2" align="center">History finds what you removed and fetches it again</td>
  </tr>
  <tr>
    <td colspan="2"><img src="docs/screenshots/main-light.png" alt="Main window in the light Daylight theme: three downloads running on the timeline, and the details panel showing the selected video with its speed graph and parts bar."></td>
  </tr>
  <tr>
    <td colspan="2" align="center">8 themes, light and dark; here Daylight</td>
  </tr>
</table>

<p align="center"><img src="assets/readme/themes.svg" width="800" alt="The eight themes: Graphite, Midnight, Abyss, Ember, Daylight, Paper, Frost and High contrast."></p>

<p align="center"><a href="docs/video/downtrail-rebrand.mp4"><img src="docs/video/rebrand-preview.webp" alt="From ByteRush to Downtrail: the new name, the new icon and the move to a transit design, before and after." width="800"></a></p>
<p align="center"><a href="docs/video/downtrail-rebrand.mp4">The rename and redesign, with sound (MP4, 48 s)</a></p>

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## Android app

Downtrail for Android shows and controls the downloads on your PC. It does not download anything to the phone.

1. Get the [APK](https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.2-android.apk) on the phone and open it. Android asks you to allow installing from your browser. It needs Android 8 or newer.
2. On the PC, turn on **Settings → Integration → Control from your phone** and choose **Pair a phone**. If Windows Firewall asks, allow Downtrail on private networks.
3. In the app, scan the QR code. Keep the phone on the same network as the PC.

The phone talks only to the PC it paired with, over an encrypted connection, with no server in between. What it receives is listed in the [privacy policy](https://smirsyad.github.io/downtrail/privacy-policy.html).

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## Browser extension

The [extension/](extension) folder holds a Manifest V3 extension for Chrome, Edge, Brave, Opera and other Chromium browsers. Firefox (140 or newer) uses a packaged build with background scripts instead of a service worker (see below).

### Install (unpacked)

**Chrome / Edge / Brave**
1. Open `chrome://extensions` (or `edge://extensions`).
2. Turn on **Developer mode**.
3. Click **Load unpacked** and choose the folder: unzip the [extension zip](https://github.com/smirsyad/downtrail/releases/download/v0.6.3/downtrail-extension-chrome-0.1.18.zip) from the release first, or use the repository's `extension` folder.
4. Pin the Downtrail icon to the toolbar.

**Firefox**

Install it from [Firefox Add-ons](https://addons.mozilla.org/firefox/addon/downtrail/). To try a build from the source instead:
1. Open `about:debugging#/runtime/this-firefox`.
2. Run `scripts\package-extension.ps1` (see [Packaging](docs/development.md#packaging-for-the-stores)), then click **Load Temporary Add-on…** and choose `dist\downtrail-extension-firefox-<version>.zip`.
3. Firefox asks before granting site access; allow it so the extension can reach the app and read cookies.

The extension talks to the app on `http://127.0.0.1:15160`. If you change the port in the app (Settings → Integration), change it in the extension's options too.

### Privacy

- Links and cookies are sent only to the app on your own computer (`127.0.0.1`).
- Cookies are sent only for single-link sends, only to that link's site, and can be turned off in the options.
- From the page itself, only the checksums for the links being sent are passed on, never the page's text.
- The app removes a download's cookie from its saved state once the download finishes.
- Nothing downloads without your confirmation in the app, unless you turn on "Start downloads from the browser without asking" there; even then, only a single link sent by the extension starts by itself.
- The `downtrail:` link the extension uses to open the app carries no links or cookies; those go to `127.0.0.1` once the app answers.
- Links that a web page (not the extension) sends to the app are marked as such in New download, never start by themselves, can't bring their own cookies, and are limited to one dialog every 3 seconds per page.

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## Using the app

- **Add**: `Ctrl+N`, the **Add** button, paste a link anywhere in the window (`Ctrl+V`), or drop links or link files on it
- **Start from the dialog**: `Ctrl+Enter`
- **Search**: `Ctrl+F`
- **Selection**: click, `Ctrl`+click, `Shift`+click, `Ctrl+A`; arrow keys, `Home`, `End`, `PgUp`, `PgDn` move, `Shift` + arrows extend
- **Enter** or **double-click** opens a finished file (or pauses and resumes one in progress), **Space** pauses or resumes the selection, **Ctrl+C** copies its links
- **Delete** removes the selection from the list (files stay), **Shift+Delete** deletes the files too, **Ctrl+Z** puts back what was just removed
- **Ctrl+Enter** shows the selected file in its folder
- **Ctrl+K** opens the command palette, **Ctrl+D** shows or hides the details panel, **Ctrl+Q** opens Queues, **Ctrl+,** opens Settings; **Ctrl +**, **Ctrl −**, **Ctrl 0** change the interface size
- **Drag** rows onto a queue in the sidebar to move them there; a finished file dragged out of the window goes to Explorer or another app
- **Right-click** a row for open, show in folder, rename or move, move to folder (several at once), show log, resume, pause, refresh link, download again, move to queue, speed limit, copy link, copy file, copy path, check file again, copy checksum and delete
- **F1** (or `?`) lists every shortcut

From the command line, or from scripts:

```sh
Downtrail.exe --add https://example.com/file.zip      # a link (repeat --add for more)
Downtrail.exe links.txt                               # every link in a text file or .url shortcut
curl -X POST http://127.0.0.1:15160/add -d '{"url":"https://example.com/file.zip"}'
Downtrail.exe https://example.com/file.zip --start --folder D:\Backups --name nightly.zip
Downtrail.exe --pause-all                             # or --resume-all
```

Options for the links: `--folder`, `--name`, `--queue`, `--connections` (1 to 32), `--checksum` and `--start`. `--start` skips the New download dialog once you turn on **Settings → Integration → Let the command line start downloads without asking**. A wrong option exits with code 2.

If Downtrail is already running, the links go to it; otherwise it starts with them in the New download dialog. The installer also adds Downtrail to Explorer's **Send to** menu (select `.url` shortcuts or link lists → Send to → Downtrail).

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## More

- [Features](docs/features.md): everything Downtrail does, area by area
- [Development](docs/development.md): building from source, the installer, code layout, packaging the extension, performance numbers, adding a language, the brand
- [Design guideline (PDF)](docs/Downtrail-design-guideline.pdf): the wayfinding system, icons, colours, type and motion

Downtrail is written in Rust. Its feature set follows [AB Download Manager](https://github.com/amir1376/ab-download-manager), with its own design. Built with **egui/eframe** (GUI) and **tokio** + **reqwest** (networking, rustls TLS).

Downtrail was called **ByteRush** until version 0.3.0; updating keeps your download list and settings.

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## License

[MIT](LICENSE)
