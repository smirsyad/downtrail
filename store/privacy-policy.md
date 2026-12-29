# Downtrail privacy policy

**Effective date:** 29 December 2026

This policy covers the Downtrail browser extension, the Downtrail desktop app and Downtrail for Android.

## Summary

Downtrail has no servers. The extension sends information only to the Downtrail app on your own computer, and the app uses it only to download the files you ask for. Apart from the downloads themselves, the app contacts the internet only to check GitHub for updates and to look for the checksums sites publish for your downloads (you can turn both off), and, only if you turn on the optional video pack, to download its programs from GitHub. If you use a proxy, the app’s web requests go through it. Only if you turn on “Control from your phone”, the app also answers the phones you pair with it, on your local network. Nothing about you is sent to us or to anyone else, and nothing is sold or shared.

## What the extension handles

When you send a link to Downtrail (by clicking a captured download, using the right-click menu, or using the popup), the extension passes these to the Downtrail app on your computer through `http://127.0.0.1`:

- the link address and, when known, the file name;
- the address of the page the link came from (referrer) and that page’s title;
- your browser’s user agent;
- the cookies of the site the link belongs to, only for a single link, and only when “Share the site’s cookies with Downtrail” is on (it can be turned off in the extension’s options).

When you choose “Download all links on this page…”, the extension reads the link addresses on that page and sends the ones matching your file types. When it sends links from a page (a captured download, “Download link with Downtrail” or “Download all links on this page…”), it also looks on that page for the checksum shown next to each link or on a line naming its file, and sends only those checksums, so the app can check the finished files. It does not send anything else from the page. When you open the extension's popup on a web page, it looks at the addresses of the video files and streams (HLS and DASH playlists) that page plays, to list them in the popup; they stay there unless you click Download, which sends that one address to the app. “Send this page’s video” sends the address of the page you are on. It appears only when the app reports that the video pack is on. To place its “Download video” button, the extension also looks for video players on the web pages you visit and reads the page’s background and text colours; nothing leaves the browser unless you click the button, which sends that video’s address or the page’s address to the app. You can turn the button off in the extension’s settings. So that a download started by a form stays in your browser, the extension also notes for a few seconds which addresses a page asked for by sending a form. It keeps only the address, in memory, never reads what was in the form, and sends nothing.

The extension stores its settings in your browser’s local storage: the app port, whether capture is on, file types, the size threshold, excluded sites and the cookie-sharing choice, and the names of the app’s queues, for “Download later”.

## What the app does with it

The app uses the link, referrer, user agent and cookies only to download the file from the site it came from. The page’s address and title are also kept with the download, so you can find it by them and reopen the page. Your download list and settings are saved on your computer in `%APPDATA%\Downtrail`. When a download finishes, the app deletes its cookies from that list.

The app also keeps, on your computer only:

- a count of how much you downloaded per day, shown on its usage page;
- the downloads you removed from the list (their link, file name, folder, size and date, up to 2,000), so you can find and download them again. Settings → General can turn this off or clear it;
- if you set your own proxy with a login, its password is kept in Windows Credential Manager and sent only to that proxy. The proxy sees the requests that pass through it, as any proxy does. With “Same as Windows”, the app reads the proxy set in Windows;
- on each finished file, a note that it came from the internet with the link it came from and the page that link was on, as browsers do (Windows’ “Mark of the Web”), so Windows can check the file before it runs. It stays with the file; the file’s Properties → Unblock removes it;
- if you turn on “Offer to download copied links”, a look at text you copy in other apps, to offer the links in it. The text is checked on your computer and not stored or sent anywhere. If you turn on the Ctrl+Alt+D shortcut, pressing it also reads the text you last copied, to put its links in the New download window.

If you use **Export** (Settings → General), the app writes your download list, queues, settings and usage counts to the file you choose. With **Back up automatically** on, it writes a copy each day on your computer and keeps the last 7. Passwords written into links, sign-in cookies and authorization headers are left out.

## Finding checksums

When “Find checksums automatically” is on (Settings → General), the app looks for the checksum a download’s site publishes, so it can check the finished file:

- it reads checksum headers the server already sends with the download;
- it asks the download’s own server for a few standard checksum files in the same folder (for example `SHA256SUMS` or `file.iso.sha256`);
- for a file from a GitHub release, it asks GitHub’s API (`api.github.com`) for the checksum GitHub publishes for that file.

These requests go only to the server the download comes from, and to GitHub for GitHub downloads. They carry no cookies or browser headers, only the app’s name and version as the user agent. What they find is saved with the download on your computer.

## Update checks (GitHub)

If you turn on **Watch for new versions** for a download that came from a GitHub release, the app also asks `api.github.com` for that repository’s latest release, once a day, until you turn it off. It is off unless you choose it.

The app’s releases are published on GitHub. For updates, the app contacts GitHub (`api.github.com` and `github.com`) only:

- to check for a newer version when it starts and once a day, when “Check for updates automatically” is on (Settings → About; you can turn it off);
- when you click **Changelog** in Settings → About, to show the release notes;
- when you click **Update now**, to download the new installer.

These requests carry only the app’s name and version (for example `Downtrail/0.2.2`) as the user agent. They contain nothing about you or your downloads, but like any web request they reach GitHub from your IP address, and GitHub’s own [privacy statement](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement) applies to them.

## Video downloads

**Streams.** For a stream (an HLS or DASH playlist), Downtrail downloads the pieces itself from the site that serves them, the way it downloads any file. Nothing else is contacted. If the extension sent the site’s cookies with the link, they are used only in requests to that site and are deleted from the list when the download ends.

**The video pack.** Video sites such as YouTube need extra programs, so Downtrail offers them as an option (Settings → Video). It is off by default, and while it is off nothing is downloaded and none of these programs is run. When you turn it on, the app first lists what it will fetch, and downloads nothing until you confirm. It then downloads three programs from their official GitHub releases (`github.com`):

- yt-dlp, which finds the video on the site and downloads it;
- ffmpeg, which joins the video and audio tracks;
- Deno, which runs the scripts some sites need.

Each file is checked against the SHA-256 checksum its release publishes, and one that doesn’t match is deleted. They are saved in `%LOCALAPPDATA%\Downtrail\tools`. If the programs are already on your computer you can use those instead, and then nothing is downloaded for them. The app never updates them by itself: it asks GitHub for a newer yt-dlp only when you click **Check for update** or **Update now** in Settings → Video. These requests carry only the app’s name and version, like the update checks above.

When you add a link from a video site with the pack on, the app runs yt-dlp on your computer. yt-dlp contacts the video site, and the servers the site uses for the video, the way a browser would: they see your IP address and the page you asked for, and their own privacy policies apply. Nothing is sent to the authors of yt-dlp, ffmpeg or Deno. If the extension sent the site’s cookies with the link, the app writes them to a temporary file for that one download and deletes it when the download ends; any left after a crash are deleted the next time the app starts, once they are a day old. New download also shows the video’s thumbnail: the app fetches that picture from the site’s image server, sending only its address. Turn off **Show video thumbnails** in Settings → Video to stop this.

You can turn the pack off at any time, and remove the programs it downloaded in the same place. Copies of the programs that were already on your computer are never touched.

## Control from your phone

Downtrail for Android shows and controls the downloads on your PC. It works only after you turn on **Control from your phone** (Settings → Integration) and pair the phone by scanning a QR code. The phone talks to the PC directly over your local network, or over a private network of your own such as a VPN, on an encrypted connection the phone accepts only from the PC it paired with. Nothing goes through a server. If none of the PC’s saved addresses answer, the phone tries the other addresses on the same Wi-Fi to find the one with the paired certificate. It sends those devices only the start of an encrypted connection; the sign-in token goes only to the paired PC.

A paired phone receives:

- the PC’s name, the app’s version, the free space in the download folder, the names of your queues and whether each is running, until when everything is paused, and whether this phone may only watch;
- for each download: its file name, size, progress, speed, state, when it was added and finished or is due to start, its number of connections and queue, the name of the site it comes from (not the full link), the last two folders of where it is saved, and its error message with links and file paths removed.

Cookies, sign-ins, request headers, full addresses and the files themselves are never sent to the phone.

A paired phone sends the links you share with it, commands such as pause, resume, retry and remove (removing from the phone never deletes a file), pausing everything, starting and stopping queues and unpairing, and, when pairing, the phone’s model name. You can rename a phone on the PC, or let it watch only.

The PC keeps its certificate and key, locked to your Windows account, and each paired phone’s name, when it paired and was last connected, and a fingerprint of its sign-in token. The phone keeps the PC’s name and local addresses, the certificate’s fingerprint, the token (encrypted by Android), the last list it received, so you can see it while the PC is away, and your appearance choice. The app is left out of Android’s backups. The camera is used only to read the QR code; no picture is saved or sent. Android may ask you to allow the app to reach devices on your local network.

If you turn on notifications in the Android app, it also stays connected to the PC while the app is closed. The PC sends it the names of the downloads that finished in the last day and of those that failed, with their error message (links and file paths removed). The phone remembers which of these it has seen, so it tells you once. It starts watching again after the phone restarts, until you turn notifications off or unpair.

Unpair in the Android app’s settings or on the PC. Uninstalling the Android app removes everything it stored.

## Virus scanning

If you turn on “Scan finished downloads”, the app asks Microsoft Defender on your computer to scan each finished file. Downtrail itself sends nothing anywhere for this. Microsoft Defender works according to your Windows security settings, which may include Microsoft’s cloud protection.

## What we don’t do

- No analytics, telemetry, advertising or tracking.
- No accounts, and no data about you sent to the developer or third parties (the update, checksum and video pack requests above carry only the app’s version).
- No sale or transfer of data, and no use of data for anything other than your downloads.

## Your control

- Turn download capture or cookie sharing off at any time in the extension’s options.
- Turn off update checks (Settings → About) and checksum lookups (Settings → General) in the app, and leave clipboard links and virus scanning off (Settings → General).
- Leave the video pack off, or turn it off and remove its programs (Settings → Video).
- Add sites the extension should never capture from.
- Remove downloads, and their saved details, in the app at any time, or uninstall the extension and app to remove everything they stored.

## Changes

If this policy changes, the new version will be published at this address with a new effective date.

## Contact

Questions: open an issue at [github.com/smirsyad/downtrail/issues](https://github.com/smirsyad/downtrail/issues).
