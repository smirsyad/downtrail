# Downtrail browser extension: store listing

Copy-ready text and answers for the Chrome Web Store, Microsoft Edge Add-ons and Firefox Add-ons (AMO).
All links are filled in; the text below is ready to paste.

## Packages and images

| Store | Package | Icon | Screenshots | Promo images |
|---|---|---|---|---|
| Chrome Web Store | `dist/downtrail-extension-chrome-<version>.zip` | `assets/chrome-store-icon-128.png` | `assets/screenshot-1…6-*-1280x800.png` | Small `assets/promo-small-440x280.png` (required), marquee `assets/promo-marquee-1400x560.png` (optional) |
| Edge Add-ons | `dist/downtrail-extension-chrome-<version>.zip` | `assets/edge-logo-300.png` | same 6 screenshots | Small `promo-small-440x280.png`, large `promo-marquee-1400x560.png` (both optional) |
| Firefox AMO | `dist/downtrail-extension-firefox-<version>.zip` | taken from the package | same 6 screenshots | none |

Screenshot 6 (link list) caption: "Download all links on this page: pick the files from a list". AMO tag: download.

Rebuild the images with `scripts\render-store-assets.ps1` and the packages with `scripts\package-extension.ps1`.

## Name and summary

- **Name:** Downtrail Download Manager
- **Summary** (Chrome and Edge, 132 characters max; also AMO's summary):
  > Send downloads, links and media to the Downtrail desktop app for fast multi-connection downloading.
- **Category:** Chrome: Productivity → Tools. Edge: Productivity. AMO: Download Management.
- **Language:** English. From extension 0.1.9 the extension itself also comes in Indonesian, Spanish, German, French, Simplified Chinese and Japanese (`extension/_locales`); the store text is English only.

## Description

> **Requires the Downtrail desktop app (Windows), free from https://github.com/smirsyad/downtrail/releases/latest.**
>
> Downtrail is a download manager that splits each file across up to 32 connections, so large downloads finish faster. They can also be paused, resumed after a restart, queued and scheduled. This extension connects your browser to the Downtrail app on your computer.
>
> **What it does**
> • Captures downloads: when you click a download link for a file type you choose (zip, exe, mp4, pdf and more), or for any file larger than a size you set, the link opens in Downtrail instead of the browser.
> • Keeps your session: files behind a login download with the same cookies and referrer the page used.
> • Right-click menu: “Download link with Downtrail” on links, “Download media with Downtrail” on images, video and audio, and “Download all links on this page…” on pages, which lets you pick the page’s files from a list in Downtrail.
> • Links in a selection: select text that contains links, right-click and choose “Download links in selection”.
> • Toolbar popup: see whether Downtrail is running, turn capture on or off, send any link, or grab every file link on the current page. It also lists the videos and streams (HLS and DASH) the page plays, each with a Download button, and, if you turned on the optional video pack in Downtrail, “Send this page’s video”.
> • A “Download video” button beside video players, never over them, in the page’s own colours. It can be turned off in the extension’s settings.
> • Opens Downtrail for you: send a link while the app is closed and it starts first (the browser asks once).
> • If the app isn’t running, captured downloads stay in your browser as usual. Nothing is lost.
>
> **Private by design**
> The extension talks only to the Downtrail app on your own computer (127.0.0.1). It has no servers, no analytics and no tracking. Cookies are shared only for the single link you download, and the app deletes them when that download finishes. Every link opens in Downtrail’s “New download” window for you to confirm, unless you choose in the app to start single links right away.
>
> Privacy policy: https://smirsyad.github.io/downtrail/privacy-policy.html

## Single purpose (Chrome Web Store)

> Hand downloads and links from the browser to the Downtrail download manager app running on the same computer.

## Permission justifications

| Permission | Justification |
|---|---|
| `downloads` | Detects downloads the user starts so matching ones can be handed to the Downtrail app, cancels the browser copy, and gives the download back to the browser if the app is unavailable. |
| `contextMenus` | Adds “Download link with Downtrail”, “Download media with Downtrail”, “Download all links on this page…” and “Download links in selection” to the right-click menu. |
| `storage` | Saves the extension’s settings (app port, capture on/off, file types, size threshold, excluded sites, cookie sharing, the video button) on the user’s device. |
| `cookies` | Reads the cookies of the site a download comes from, only for that single link, so downloads that require the user’s login work in the app. Sent only to the local app; can be turned off in the options. |
| `scripting` | When the user chooses “Download all links on this page…”, reads the link addresses on that page so they can be sent to the app. When links are sent, looks on their page for the checksum shown for each file, so the app can check the downloads; only those checksums are sent, to the local app. When the user chooses “Download links in selection”, reads the links inside the selected text. When the popup is opened, lists the video files and stream playlists (.m3u8, .mpd) the page plays so the user can send one to the app. Runs only on those user actions. |
| `notifications` | Tells the user when the Downtrail app isn’t running or a link couldn’t be sent. |
| `webRequest` | Notes which page responses answered a submitted form, so those downloads stay in the browser: the app is only given an address and couldn’t send the form’s data again. Watches page and frame responses only, keeps the address in memory for a few seconds, and changes no request (except in Ladybird, see the next row). |
| `webRequestBlocking` (Firefox package only) | Used only in the Ladybird browser, which installs this package and doesn’t report downloads the user starts. There, a page or frame response that is a download matching the user’s capture rules is stopped and its address handed to the app, only while the app is running. Firefox never takes this path. |
| Host permission `<all_urls>` | Needed to read cookies for, and collect links from, whatever site the user downloads from (unknown in advance), and to reach the local app at `http://127.0.0.1`. A content script on web pages looks for video players, to place a “Download video” button beside them; it reads the player’s address and the page’s colours, and sends nothing unless the user clicks the button. |
| Remote code | No. All code ships in the package; nothing is downloaded or evaluated at runtime. |

## Data usage answers

The extension sends download links, file names, the referrer, the browser user agent and (optionally) the site’s cookies **only to the Downtrail app on the same computer** over `127.0.0.1`. Nothing is sent to the developer or anyone else.

**Decision for you before submitting:**

- **Chrome Web Store, Privacy practices tab.** The recommended, conservative choice is to declare **Authentication information** (cookies) and **Web history** (download links). Then tick all three certifications: you don’t sell or transfer the data, don’t use it for unrelated purposes, and don’t use it for creditworthiness. Reviewers expect a declaration for an extension with the `cookies` permission, and declaring it avoids a rejection over undeclared data.
- **Firefox AMO.** The package declares `data_collection_permissions: { required: ["none"] }`, because Mozilla’s definition covers data leaving the device, and this data doesn’t. If a reviewer disagrees, change it to `["authenticationInfo", "browsingActivity"]` in `extension/manifest.json`. Firefox will then show those categories at install time.
- **Edge.** Edge has no data form; link the privacy policy.

## Notes for reviewers

> This extension needs the Downtrail desktop app, which listens on `http://127.0.0.1:15160`. To test without it, open the popup: it shows “Not running”, and browser downloads continue normally. With the app running, click any link to a .zip file: the browser download is cancelled and the link opens in the app’s “New download” window.
>
> The package contains no minified or generated code.

## Checklist before submitting

- [x] Publish the privacy policy (`privacy-policy.html`) at a public URL (done: https://smirsyad.github.io/downtrail/privacy-policy.html).
- [x] App download link and privacy policy contact filled in.
- [ ] Bump `version` in `extension/manifest.json` for every new upload, then run `scripts\package-extension.ps1`.
- [ ] Chrome: one-time developer registration fee; Edge and AMO are free.
