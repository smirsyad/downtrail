<p align="center"><b>English</b> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.es.md">Español</a> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a></p>

<p align="center"><img src="assets/readme/logo.svg" width="112" alt="Downtrail logo"></p>

<h1 align="center">Downtrail</h1>
<p align="center">A fast multi-connection download manager for the desktop, with an animated interface and a companion browser extension.</p>

Downtrail is written in Rust. Its feature set follows [AB Download Manager](https://github.com/amir1376/ab-download-manager), with its own design. Built with **egui/eframe** (GUI) and **tokio** + **reqwest** (networking, rustls TLS).

Downtrail was called **ByteRush** until version 0.3.0; updating keeps your download list and settings.

## Download

Downtrail 0.4.3 for Windows 10 and 11 (x64).

<table>
  <tr>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.3/Downtrail-0.4.3-setup-x64.exe"><img src="assets/readme/installer.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.3/Downtrail-0.4.3-setup-x64.exe">Installer</a></b><br>
      <sub>8.2 MB. Adds Downtrail to the Start menu and Send to. Updates itself from Settings → About.</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.3/Downtrail-0.4.3-windows-x64.zip"><img src="assets/readme/portable.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.3/Downtrail-0.4.3-windows-x64.zip">Portable zip</a></b><br>
      <sub>8.8 MB. No setup: unzip and run Downtrail.exe. For a USB stick, add an empty file named <code>portable</code> next to it.</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://addons.mozilla.org/firefox/addon/downtrail/"><img src="assets/readme/browser-extension.svg" width="64" alt=""></a><br>
      <b><a href="https://addons.mozilla.org/firefox/addon/downtrail/">Firefox add-on</a></b><br>
      <sub>From Firefox Add-ons. For Chrome, Edge and other Chromium browsers, get the <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.3/downtrail-extension-chrome-0.1.12.zip">extension zip</a> (<a href="#install-unpacked">how to install</a>).</sub>
    </td>
  </tr>
</table>

Already installed? Settings → About → **Update now** installs the latest version in place. Older versions and checksums are on the [releases page](https://github.com/smirsyad/downtrail/releases).

## Highlights

- **Fast.** Up to 32 connections per file. A connection that finishes takes over half of the largest part left, so none sits idle. Downloads resume after a restart and after the network drops.
- **Video.** HLS and DASH streams download with nothing extra. An optional video pack adds YouTube and other video sites, with qualities and sizes listed, and playlists you tick from a list.
- **Browser extension.** Chrome, Edge and Firefox send downloads with the page's cookies, list the videos and streams a page plays, and send the links in selected text.
- **Queues and scheduler.** Any number of queues with their own times, speed limits per queue or per download, a limit for set hours, and a start time for a single download.
- **Checks what it saves.** Finds the checksum a site publishes and verifies the file. Optional Microsoft Defender scan, and the Mark of the Web so SmartScreen still checks it.
- **Add anything.** Paste many links, give a range (`photo[001-120].jpg`), use FTP, or share links from Google Drive, Dropbox and SharePoint. Tick what you want from a list with sizes and a filter box.
- **Tidy afterwards.** Unpacks `.zip`, `.7z`, `.rar` and `.tar`. Categories, tags, saved views, a "When it finishes" action per download, and `Ctrl+K` to find any command.
- **Private.** No account, no analytics. Usage statistics stay on your PC, site passwords go to Windows Credential Manager, and the video pack stays off until you turn it on.
- **Light.** About 200 MB with the window open, 2 to 20 MB in the tray, and still quick with 30,000 downloads in the list ([numbers](docs/development.md#performance)).
- **Made for daily use.** 8 themes, motion that explains what happened (and stops with Reduce motion), 7 languages, screen reader support and a portable mode.
- **Read at a glance.** The line down the list shows what each download is doing: checking or unpacking, waiting to retry, counting down to its start, or running out of view. Finished ones show the time taken and average speed, with an optional sound.

Every feature is listed in [Features](docs/features.md).

<p align="center"><a href="docs/video/downtrail-highlights.mp4"><img src="docs/video/preview.webp" alt="A 60-second tour of Downtrail: one connection against eight, the list on its trail line, the details panel, choosing a video's quality, every file on a page, queues and the scheduler, download usage, and switching between dark and light." width="800"></a></p>
<p align="center"><a href="docs/video/downtrail-highlights.mp4">Watch with sound (MP4, 60 s)</a></p>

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
    <td width="50%"><img src="docs/screenshots/usage.png" alt="Download usage, last 30 days: today 2.08 GB, this month 18.7 GB, a daily average and the 30-day total, a bar per day, and below it the top sites, file types and busiest hours (most between 03:00 and 04:00)."></td>
    <td width="50%"><img src="docs/screenshots/settings.png" alt="Settings with a search box and tabs for General, Network, Appearance, Integration, Rules, Video and About. The General tab is grouped under headings: App, with the language, what closing the window does, and switches for starting with Windows and offering copied links, then Saving files."></td>
  </tr>
  <tr>
    <td align="center">How much you downloaded, from where, of what, and when</td>
    <td align="center">Resumes after the network drops and retries failed downloads; site rules have their own tab</td>
  </tr>
  <tr>
    <td colspan="2"><img src="docs/screenshots/main-light.png" alt="Main window in the light Daylight theme: three downloads running on the timeline, and the details panel showing the selected video with its speed graph and parts bar."></td>
  </tr>
  <tr>
    <td colspan="2" align="center">8 themes, light and dark; here Daylight</td>
  </tr>
</table>

## Browser extension

The [extension/](extension) folder holds a Manifest V3 extension for Chrome, Edge, Brave, Opera and other Chromium browsers. Firefox (140 or newer) uses a packaged build with background scripts instead of a service worker (see below).

What it does:

- **Captures downloads.** When you click a download link whose type is in the list (zip, exe, mp4, pdf…) or that is larger than 25 MB, the browser download is cancelled and the link opens in Downtrail's *New download* dialog, together with the page's cookies. If the app isn't running, the browser keeps the download.
- **Context menu.** *Download link with Downtrail*, *Download media with Downtrail* (images, video, audio) and *Download all links on this page…*, which sends every file link on the page to a list in Downtrail; links of types not in your list come unticked.
- **Opens the app.** Sending a link from the menu or the popup while Downtrail isn't running opens it first (the browser asks once), then hands the link over. Captured downloads never open it. Switchable in the options.
- **Start without asking.** With Settings → Integration → "Start downloads from the browser without asking" on in the app, a single link from the extension starts right away, with Undo. Off by default.
- **Popup.** Shows the connection status (with an Open Downtrail button when the app isn't running), a capture on/off switch, a button that lets just the next download stay in the browser, a box to send a link, and a button to send every downloadable link on the current page.
- **Download video button.** A button beside each video player on a page, never over it, in the page's own colours; × hides it, and the options page turns it off. Chromium browsers leave it off YouTube.
- **Videos and streams on this page.** The popup lists the video files the page plays (also inside embedded players) and the streams it loads in pieces (HLS and DASH), with a Download button each; Downtrail fetches streams itself. With the video pack on, **Send this page's video** sends the page's link for Downtrail to find the video. Chromium browsers hide that button on YouTube; Firefox shows it.
- **Links in a selection.** Select text that contains links, right-click and choose *Download links in selection*.
- **Checksums from the page.** When it sends a link, or all links on a page, it looks on that page for the checksum shown next to each link or on a line naming its file, and passes just those hashes along, so Downtrail can check the finished files. If it can't tell which hash belongs to a file (several next to it, or one shared by two links), that file gets none.
- **Options page.** App port, opening the app when it isn't running, file types, size threshold, a size below which files stay in the browser, excluded sites and cookie sharing.

### Install (unpacked)

**Chrome / Edge / Brave**
1. Open `chrome://extensions` (or `edge://extensions`).
2. Turn on **Developer mode**.
3. Click **Load unpacked** and choose the folder: unzip the [extension zip](https://github.com/smirsyad/downtrail/releases/download/v0.4.3/downtrail-extension-chrome-0.1.12.zip) from the release first, or use the repository's `extension` folder.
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

## More

- [Features](docs/features.md): everything Downtrail does, area by area
- [Development](docs/development.md): building from source, the installer, code layout, packaging the extension, performance numbers, adding a language, the brand

## License

[MIT](LICENSE)
