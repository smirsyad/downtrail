# Changelog

## Extension 0.1.19 (2026-12-31)

The desktop app and the Android app are unchanged.

### New
- Browser extension: downloads are captured in the Ladybird browser, which doesn't tell extensions about the downloads you click. There the extension takes the download from the server's response. The Firefox package asks for one more permission for this (`webRequestBlocking`).

## 0.6.3 (2026-12-30)

The Android app and the browser extension are unchanged: this release carries the 0.6.2 APK and extension 0.1.18.

### New
- Task groups: links added together can stay together. The New download dialog has "Keep as one group" (on for two or more links) with a name. In the list a group is one row, with one stretch of its bar per file; open it and its files hang on a branch of the trail. Pause, resume or retry only the failed files from the group's row, or ungroup it from its menu.
- Bring your downloads over from a browser: Settings → General finds the download list of Chrome, Edge, Brave, Vivaldi, Opera, Opera GX, Chromium and Firefox. Only that list is read, from a temporary copy that is deleted right after. Finished files still on the PC arrive as finished; cancelled and blocked downloads are left unticked.
- The welcome card on a first run has a fourth step, Bring your downloads, which opens those imports.
- Settings → Appearance → Graphics: choose what draws the window (Automatic, DirectX 12 or Vulkan). Holding Shift at start-up goes back to Automatic.
- A finished download's row offers Show in folder beside Open when you point at it.
- Encrypted FTP (FTPS): `ftps://` and `ftpes://` links download like `ftp://` ones, with the server's certificate checked and no falling back to plain FTP.

### Changed
- A failed download's row button is a retry arrow, so it no longer looks like a paused one.
- The starfield behind the wordmark and on About draws on every refresh of the screen. It uses more of the processor while it runs; on battery it stays at 60 frames a second.
- Changing the theme or accent now runs the wordmark's stripe along the foot of the top bar (in a dialog, a station runs its header stripe), instead of sending rings out from the pointer.
- The browser integration indicator in the status bar is shorter: "Browser" beside its dot. The port and the extension's state are on hover.
- A quieter status bar: the speed is faint while nothing downloads, retrying and failed downloads share one place, and there is one speed limit chip (queue limits on hover).

### Fixed
- Right-clicking one of a row's buttons, at the end of the row, opens the row's menu instead of doing nothing.
- Right-clicking on the edge of an open menu no longer moves the highlight to the row behind it while the menu stays on another file.
- The starfield no longer stutters on screens faster than 60 Hz.
- The download list's scroll bar no longer resizes the window when you reach for it.
- A video stream's manifest made to be slow to read can no longer tie up the app (updated the XML reader, RUSTSEC-2026-0194, and the JSON library).
- The countdown before sleep or shutdown is silent when alert sounds are off, and during quiet hours.
- Installers from earlier updates no longer stay in the Temp folder.
- Making the window shorter no longer jumps a list you haven't scrolled to the bottom.
- Dialogs no longer look soft for a moment after opening and then snap sharp.
- A long error in the status bar no longer runs over the speed in a small window.

## 0.6.2 (2026-12-30)

### New
- Sounds that say what happened: a queue finished, a download failed, a file that is unsafe (virus or wrong checksum), a full disk or the data limit, and a phone just paired. Each alert can be switched off.
- Three volume levels for the sounds, and buttons to hear them.
- Bring your list from another download manager: an aria2 or Motrix session file, an IDM export file, Gopeed's database, downloads copied as JSON from AB Download Manager, or a text file of links (Settings → General). Downloads arrive paused.
- Windows contrast themes: when one is on, Downtrail uses its colours.

### Changed
- Sounds are now on, also after updating and if you had turned the finish sound off. Turn them off under Settings → General.
- A new finish sound.
- The in-app updater downloads a copy of the installer under its own name (`-update-`), so GitHub counts updates apart from new downloads. The app sends nothing extra.

### Fixed
- On a PC where the first graphics renderer fails, opening Downtrail again no longer starts a second copy.
- Copied links aren't offered during quiet hours.
- Phone control no longer fails with "address in use" after a change to the browser integration settings.
- Extension: a link typed in selected text keeps the brackets that belong to it.

### Android app

#### New
- The app and its notifications are in the same eight languages as the desktop: English, German, Spanish, French, Indonesian, Japanese, Brazilian Portuguese and Simplified Chinese. It follows the phone's language.
- A faint tick as the download list scrolls, one per download. It follows the phone's touch vibration setting and can be turned off in Settings.
- Failed downloads have their own notification channel, so they can be heard with finished ones muted.
- A link shared while the PC is away is kept on the phone and sent when the PC answers. It can be removed before then.

#### Changed
- Large text: buttons, the header and rows grow to fit, and side-by-side choices stack.
- Better with screen readers: headings, on and off states, the state of a download and the queue a button belongs to are read out.

#### Fixed
- Pairing when the PC has too many phones says so, instead of calling the code used up.
- The Quick Settings tile no longer shortens a pause it hadn't shown yet.

## 0.6.1 (2026-12-29)

### New
- Quiet hours: no desktop notifications or chime between the times you set (Settings → General).
- Clicking a notification selects that download, and a failed one has a Retry button.
- A button under the phone settings lets Downtrail through the Windows Firewall. It asks for administrator rights once and allows your local network only.
- Paired phones show when each was last connected, and can be renamed or set to watch only.
- The status bar shows when a phone is connected, and the PC says when a phone pauses or removes something. A removal can be undone.

### Changed
- The browser extension now asks for the webRequest permission, to tell a download that a form started.
- Uses much less memory with the window open: about 135 MB instead of 210 MB during downloads on Vulkan, and 85 MB instead of 400 MB on PCs that draw with Direct3D 12.

### Fixed
- A site whose name starts with "127." no longer skips your proxy.
- Chrome, Edge and Brave are recognised as the extension again, so "Download later" and the queue names are back and the extension is listed in Settings → Integration.
- A download started by a form stays in the browser, instead of being fetched again without what the form sent.
- Extension: FTP links can be sent from the right-click menu, a video inside a frame is downloaded with the frame as its referrer, and "Never capture" works with non-English site names.
- Extension: the video button appears once the video pack is turned on, without reloading the page, and the options page follows changes made elsewhere and saves as you type.
- Extension: right-clicking a picture or video that has no web address no longer says there are no links.
- Extension: in Firefox, a download that finished before it could be handed over is no longer downloaded twice.
- Very long link lists from the extension are no longer cut off.
- A link from a phone written as "HTTPS://" is accepted.
- Mirrors accepts good mirrors for Dropbox, SharePoint and Google Drive links.
- A daily backup that fails is reported.
- Closing the leftovers window stops the file comparison, which now shows its progress.
- A download removed from a phone can be brought back with Ctrl+Z.
- A missed "Finish by" time clears itself.
- A found update no longer disappears when the next check fails.
- File names sent as ISO-8859-1 are read correctly.
- A size just under a unit no longer shows as "1024 KB".
- Link ranges expand when the address is IPv6.
- Unpacking a RAR or .tar.gz checks free space against the unpacked size.
- Video streams wait as long as a busy server asks.

### Android app

#### New
- Notifications when a download finishes or fails on the PC, also while the app is closed. Turn it on in the app's settings. Tapping one opens that download, and a failed one has a Retry button.
- Finds the PC again when the router has given it a new address, without pairing again.
- Pause everything for a while and resume, and start or stop queues. A Quick Settings tile pauses the PC for an hour.
- Remove asks once more before it removes.
- Says which side to update when the PC and the phone don't match.

#### Changed
- Looks more like the Windows app: buttons are sign plates with their pictogram, sheets have the dark station-sign header, rows carry a file type sign, choices are stations with a check, notifications have a line switch, and the text box, icons and messages match.
- Runs lighter: the list uses about a quarter less processor time while something downloads, and the app is about a fifth of its former size.
- A press darkens the place under the finger instead of rippling or bouncing.

#### Fixed
- Settings and the pairing steps no longer scroll underneath the phone's navigation buttons.
- A QR code the PC turns down is no longer sent over and over until the PC blocks the phone.
- Unpairing on the phone takes it off the PC's list too.
- Links ending in ")" or "]" are no longer cut short.
- Errors from the details panel are shown in it, not behind it.
- A link that couldn't be sent stays in the form.
- "Up next" reads in the order the PC starts it.
- The list kept for offline has the last change, and "As of" is when the PC was last heard.
- The queue chosen for a link no longer shifts when the queues change.
- The notification switch turns Off when watching stops by itself, and a download that fails again is told again.
- The app and its notifications no longer search the network at the same time.
- Tapping the circles in a chooser works, not only the words.
- Sizes read the same as on the PC.

## 0.6.0 (2026-12-29)

### New
- Control from your phone: turn it on in Settings → Integration, then scan a QR code to pair. It is off until you turn it on and answers only devices on your local network, over an encrypted connection.
- Downtrail for Android (first version): see the PC's downloads live, with details and parts; pause, resume, retry and remove them; send links to the PC, also from another app's Share menu.
- The Android app keeps the last list while the PC is asleep or away, and reconnects by itself.
- The Android app has settings for appearance, permissions and unpairing.
- The PC says when a phone pairs or adds a download, and you can unpair one phone or all of them.
- Mirrors: right-click a download → Mirrors to add other links to the same file. Its parts are shared between them, and one that stops answering is left out.
- Refresh link can take the new link from the browser: it reopens the page, and the next download of that file from the extension resumes the old one.
- Drag a waiting download up or down to change when its queue starts it.
- Several downloads finishing together show one desktop notification with the count.

### Fixed
- Restoring the window from minimized no longer flashes an oversized Add button before the window opens, and the sidebar no longer collapses while minimized.
- A file named like a Windows device (NUL, CON, COM1) is saved with "_" in front. A download called NUL used to finish with no file on disk.
- Removing the unfinished downloads of a running queue, or moving them out of it, no longer sets off its "when done" action such as shut down.
- An archive is no longer deleted after unpacking when nothing came out of it, and a RAR that fails without a message counts as failed.
- A backup or export that can't be written completely leaves no half file behind.
- Exporting a CSV says why it didn't work, for example when the file is open in a spreadsheet.
- Links written as "HTTPS://" work on the command line, and dropped text files and shortcuts saved as Unicode or with accented characters are read.
- A malformed reply from an FTP server is reported as an error.
- A finished file that can't be read is no longer reported as a checksum mismatch.
- A multi-part RAR is kept after unpacking, where only its first part used to be deleted.

## 0.5.7 (2026-12-28)

### New
- Right-click a waiting download → Move to queue: start it next, earlier or later.
- New download shows the free space in the folder, and warns when the file won't fit.
- New download offers the folders you picked recently.
- A download can start on a later day, not only at the next time the clock comes round.
- Ctrl+Z puts back what was just removed from the list.
- Ctrl+Enter shows the selected file in its folder.
- Clear finished: right-click the Remove button, or find it with Ctrl+K. Cleared downloads stay in History.
- Verify checksum: give a finished file the checksum it should have.
- Copy SHA-256 of any finished file.
- Settings → General can back up the list and settings every day, keeping the last 7.
- Settings → General has separate switches for notifications about finished and failed downloads.
- Hibernate is a choice when downloads finish, from the tray menu and per queue.
- The extension has "Download later" on links and in its window, with a choice of queue.
- The extension's window can stop capturing downloads on the current site.

### Changed
- The list remembers its sort order after a restart.
- "Up next" lists downloads in the order their queue starts them, the next one on top.
- "Resume all" starts no more in each queue than its "downloads at once" allows; the rest wait their turn.
- Importing a backup asks before taking over anything that makes Downtrail run a program.
- Downloads cleared by age go to History.

### Fixed
- Pressing Enter on the "Also delete files" switch no longer confirms the deletion, and pressing Enter on Cancel no longer renames a file or starts a checksum check.
- Exports and backups no longer hold passwords written into links.
- Importing a backup asks before taking a queue that sleeps or shuts down the PC, and brings the Main queue's settings along.
- A queue's stop time is honoured after the PC has slept through it.
- "Start earlier" and "Start later" skip paused and failed downloads, and removing a queue no longer scrambles the order of the Main queue.
- "Copy SHA-256" no longer writes over something you copied while it was working.
- "Download later" opens the New download dialog for a web or video page instead of saving the page.
- Extension: the video button no longer offers an earlier video on sites that change video in place, signed-in downloads work from Firefox containers, private-window downloads stay in the browser, and a pasted address works in the "never capture" list.
- FTP servers that reply in other than UTF-8 connect, and a link with only a user name uses the saved password.
- Older Google Drive links that carry a resource key download.
- Non-English file names show correctly when picking files from a zip.
- The New download dialog stays responsive when its folder is on a network drive that doesn't answer.
- A misspelt command-line option is reported instead of ignored.
- Exported backups no longer contain sign-in cookies or authorization headers.
- A file in a .tar or .zip with a colon or other reserved character in its name unpacks as a file of its own, and two entries with one name are both kept.
- HLS streams that change their initialization section partway come out complete.
- DASH streams made of several periods are downloaded whole, or refused if they can't be joined, instead of stopping after the first.
- A queue no longer reports it has finished, or shuts the PC down, while a retry is still planned.
- A download too large for the disk, from a server that can't resume, waits for room instead of starting over again and again.
- A queue's stop time after midnight works when the next day isn't ticked.
- Video downloads keep to the queue's limit, the timetable and slow-downs.
- The video button on a page keeps apart players whose links differ only after the question mark.
- File names sent by servers with semicolons or accented letters come through whole.
- Links ending in ")" or "]" keep it.
- Very long file names are shortened so the file can be saved.
- Empty (0-byte) files download instead of failing.
- After a lost connection, every waiting download's server is checked, not only the first.
- "Update now" keeps a for-all-users installation for all users.
- Deleting a video or stream also removes its separate picture and sound pieces.
- "Watch for new versions" no longer changes the 64 in x64 when looking for the next version's file.
- A rule's folder typed without a drive is inside the download folder.
- In Queues, Tab reaches the weekdays, Start now and Done.
- Settings, New download, Queues and the sidebar scroll to the control the keyboard is on.
- Dialogs no longer have three unnamed Tab stops before the close button.
- Column headings and day headings can be reached and used from the keyboard.
- Screen readers hear the row the arrow keys move to.
- The details panel can be resized from the keyboard, and a greyed Pause button is named.
- Toolbar buttons are reached from left to right.
- Theme cards, accent colours, queue names, status bar items and the details tabs show where the keyboard is.
- Screen readers announce single choices as radio buttons.
- Moving through the sidebar with the keyboard outlines the whole row again, instead of showing four dots at its corners.
- A queue's start and stop button can be reached from the keyboard: Tab to the queue, then Tab once more.
- In the Queues heading, Tab reaches + before the gear, in the order they are shown.

## 0.5.6 (2026-12-27)

### Changed
- While something downloads, the logo beside the name and on About drops its arrow into the platform, as the logo on an empty list does.

### Fixed
- The connecting animation is smooth: the signal's tail runs into each station instead of vanishing, and the line morphs into the download bar when the server answers.
- The progress bar no longer snaps when a download changes state: it fades in and out, its chevrons and live dots fade on pause, resume and finish, and a finishing bar runs on from where it was instead of jumping ahead.
- Speed, time left, status words and marks, the details panel's buttons and facts, the speed graph and the status bar's progress line now fade between states instead of switching at once.
- A file that changes on the server partway through a download is no longer mixed from two versions: the download starts over. A part sent from the wrong place in the file is refused.
- Downloaded data is written to disk before the saved progress counts it, so a power cut can't leave blank stretches marked as done.
- When a busy server says how long to wait, Downtrail waits that long, up to 10 minutes.
- A slow disk no longer freezes speeds and queues while progress is saved, and creating a large file no longer holds up other downloads.
- After the PC wakes from sleep, the speed graph is no longer padded with a burst of readings.
- A crafted FTP link with line breaks in it can no longer send extra commands to the server.
- A video stream server that ignores which part was asked for no longer gets the whole file saved as one piece.
- An FTP download of unknown size that is cut off is no longer marked as finished.
- Unpacking a password-protected zip or 7z says it needs a password, not that it is damaged.
- Web pages can no longer read which version of Downtrail is running.
- Day group headings, the parts map and the Folder and Copy link buttons now change smoothly when a download pauses or finishes.

## 0.5.5 (2026-12-27)

### New
- Download in order: right-click a download and it fills from the front, so a video can be played before it finishes.
- Pause for a while: right-click Pause on the toolbar, or use the tray menu or Ctrl+K, to stop everything for 30 minutes, 1 hour, 2 hours or until 8:00. Click the status bar to resume sooner.
- Stop a queue after the running downloads finish: right-click the running queue.
- Settings → Network: limit how many downloads run from one site at once.
- Settings → Network: a monthly data limit that warns at 80% and can pause downloads at 100%.
- Export download usage and history as CSV.
- Click the thin parts bar in the details panel to open the parts map.
- Browser extension shortcuts: Alt+Shift+L sends this page's links, Alt+Shift+K turns capture on and off. Change them in your browser's extension shortcut settings.
- Portuguese (Brazil) for the app, the installer and the browser extension.
- An installer and a portable zip for ARM64 PCs.

### Changed
- With the proxy set to "Same as Windows", setup scripts (PAC) are now read.
- An empty list shows the app icon without the line and dot above it; every few seconds its arrow drops into the platform and a new one arrives.
- The progress bar is thicker and has no dot at its head, so it no longer looks like a slider. While downloading, direction chevrons run along it, faster with the speed; paused, it is a tint inside an outline; failed, it ends in a buffer.
- The part bars in the details panel's Connections tab match the list's.
- A download that finishes fills its bar, sends out one outline and fades. A part split off grows its mark in the parts map.
- While a download is connecting, a signal runs along its empty line to the far end and back, in place of a dot pulsing at the start.
- The first-run card arrives step by step, with its three steps as stops on a line, and fades into the list when you skip it.
- The thin parts bar under the details panel has the same ticks and stops as the parts map, in place of plain dashes.

### Fixed
- With reduced motion on, the streaks behind the logo are gone instead of frozen as dots.
- The "Start with Windows" switch on the first-run card no longer overlaps its description.
- In the smallest window, the Copy link button in the details panel no longer runs into the facts beside it.

## 0.5.4 (2026-12-27)

### New
- Command line: `--folder`, `--name`, `--queue`, `--connections` and `--checksum` go with a link, `--start` adds it without the dialog (off until you turn it on in Settings → Integration), and `--pause-all` and `--resume-all` work from scripts.

### Changed
- The waiting and working animations follow the transit design: a stop on a line while connecting, shuttling between two stations while checking a link or looking for leftovers, and a redrawn part map and drop target. Finished downloads no longer show a part bar.
- The line under each group heading in Settings is thinner.
- In the smallest windows the details panel is shorter, so the list keeps more of its rows.
- Queues and scheduler: the three top settings line up in one column, and with the scheduler off its times and days can be read and filled in.
- New download: a long "Save to" path is shortened in the middle, so the folder's name stays in view.
- A stopped download's details show its average speed so far.
- The icon on Resume, Pause and the other main buttons has a shorter divider, so it no longer looks like a second button.

### Fixed
- A Settings page no longer settles by a pixel after you switch to it.
- A download added for later no longer overwrites a file that took its name in the meantime; it saves under a new name.
- Deleting a download "with its files" before it had written anything no longer deletes another file of the same name.
- Importing a backup now applies site logins, the proxy, custom categories, browser integration and queue speed limits straight away.
- A web page that sends a link with a plain image or link request is now named as a web page in the New download dialog, and is held to one every few seconds.
- The "more below" arrow no longer covers the part bar or floats in the middle of a footer.
- A two-line entry in Keyboard shortcuts no longer crowds the line under it.
- A screen reader can no longer press buttons behind an open dialog.

## 0.5.3 (2026-12-26)

### New
- Copy problem report: right-click a failed download. Its error, log and versions go on the clipboard, with links shortened to site and file name and your user folder hidden.
- A shortcut for copied links: with it on (Settings → General), Ctrl+Alt+D in any app opens New download with the link you copied.

### Changed
- In the right-click menu, "Remove from list" shows the bin, as on the toolbar, and "Delete with file" has its own icon: a page with a cross.
- The desktop notification card has the same small corner radius as the rest of the app (Windows 11).

### Fixed
- The "Queues and scheduler" window is no longer wider than its header. In longer languages the stop time moves to a line of its own.
- The New download window no longer shrinks by a couple of pixels when the link box is clicked.
- German: the Ctrl+Enter hint in New download no longer runs into the Cancel button.
- Cut-off text is fixed in several languages: the date column header, the month's total and today's total in the sidebar, "All downloads", the busiest-hours line and the main queue's name.
- The usage chart and the "Last" line no longer show English dates in other languages.
- Queues and scheduler: the main queue's name box shows the translated name, like the list beside it.
- German speed limit choices fit on one line, and the Japanese credits no longer wrap to a single character.

## 0.5.2 (2026-12-26)

### New
- Watch for new versions: right-click a file downloaded from a GitHub release. Once a day Downtrail asks GitHub for the latest release, and offers the new version of the file when there is one.
- "Check for a new version now" under Updates in the right-click menu of a watched download. It covers every watched download selected, and says when there is nothing newer or GitHub can't be reached.
- Leftovers warns when every copy of a duplicate file is ticked.
- Sorting rules show a folder's whole path when the pointer rests on it.
- Where a download came from: with the browser extension, Downtrail keeps the page's title and address. Search finds downloads by either, the details panel shows the page, and the right-click menu reopens it.

### Changed
- The app icon no longer has a white border: the arrow and platform bar sit on plain blue everywhere, in the app, the installer, the browser extension and the README.
- Windows lists the app as "Downtrail" (tray icon list, Task Manager), no longer "Downtrail Download Manager".
- Extension: switches, buttons, fields, the status sign, video rows and the "Download video" button on pages now ease in and between states.
- Settings: the page list closes up in a short window, and the search box is taller, with the same space above it as beside it.
- Station controls such as "When I close the window" keep their stations close together on a wide page, starting at the left, instead of spreading across it.
- Desktop notifications are Downtrail's own cards at the bottom right of the screen, in the app's theme, with Open and Show in folder for a finished file. While a full-screen program or presentation is running, they go through Windows as before.
- Sidebar: the lines beside the section headings are thinner.
- Animation: drop-down rows, the number fields' steps, the search results and clear button, the arrow to an off-screen download and the details grip now ease between states; rows added to or removed from the file name rules, categories and speed timetable fold open and shut; History and Leftovers no longer jump.
- The pulsing ring around "Stop queue" has the same corners as the button.
- Extension: switching capture off folds the line under it away, the "Download video" button fades when closed and eases to its new width when its words change, and the connection status no longer snaps.
- Download usage: lines beside the three headings, heavier borders on the totals and squarer bars.
- Leftovers' findings fold in when the search ends, clearing the History fades to the empty message, and the extension popup's changing words fade.
- Download list: progress is a thin route line with a station dot at its head. A running download's dot sends out a ring, in place of the moving shine.
- Taskbar: the running-downloads badge is a smaller blue sign plate instead of a violet-blue disc.
- Light themes: the sidebar stands apart from the list without a border, in a darker grey in Daylight, a deeper sand in Paper and a clearer blue in Frost.

### Fixed
- Themes: stripes and lines that run in the accent colour, under dialog headers, the app name, buttons, drop-downs and number fields, now show clearly in every theme; so do the rails beside headings.
- Details panel: for a moved or deleted file, the buttons no longer run into the facts beside them.
- The search box's hint no longer runs into the "Ctrl+F" label (seen in German).
- Settings: the Network page no longer moves up and down as the "= MB/s" line beside Max speed comes and goes.
- Settings compares your browser extension with the current one (it still expected 0.1.10).
- Extension: "Download all links on this page" no longer turns invisible after it finds no links.
- Extension: the video rows in the popup have space between them, the wide buttons are the same height, and the two size fields in its settings line up.

## 0.5.1 (2026-12-25)

### New
- Proxy support: follow the Windows proxy, connect directly, or set an HTTP or SOCKS5 proxy with a login and a list of sites that skip it. A site rule can skip it too.
- Sorting rules: send files with a matching name (such as `*.iso` or `report*`) to their own folder.
- History: downloads you remove are remembered on your PC, so you can find them and download them again (Ctrl+H). It can be turned off or cleared.

### Changed
- Lines with stops are thinner everywhere (page list, choices, switches, timetables and queue list), with smaller stops. The chosen stop shows an icon or a check instead of a white fill.
- Checkboxes, number fields and dropdowns are redrawn as sign plates: a square box with a tick, a value between minus and plus cells, and a list whose choices are stops on a line.
- The link list in New download has one checkbox to pick all or none.
- Sliders are lines with a stop to drag, blue up to the value, with a mark for each step where there are only a few.

### Fixed
- Downtrail now uses the proxy set in Windows; before, it only read the proxy environment variables.
- With "Sort into folders by type" on, a site rule's folder is no longer replaced by the type folder.
- The toolbar's icon buttons (details panel, filters and the rest), status highlights and focus outlines have the same square corners as other buttons.
- Status dots and accent color swatches are round, like the stops on the trail.
- Settings: the corners of the theme previews are clean.
- Settings: switches keep clear space from the text beside them.
- Settings: the page text stands further from the line beside the page list.
- Settings: long program paths on the Video page no longer run under their buttons or widen the window, and the program names line up with those buttons.
- Settings: site rules no longer run past the edge of the window in German.
- Settings: the theme previews reach the right edge, "Max speed" is no longer indented, and the search box hint fits in German and French.

## 0.5.0 (2026-12-25)

Downtrail looks and sounds new: the design now follows transit signs, from the app to the browser extension.

### New
- You can limit speed at up to four different times, shown on a line for today.
- Waiting and running downloads now say about when they will start and finish.
- Each queue has its own line color, and the scheduler shows its hours on a 24-hour line.
- A new finish sound: three rising notes, like a station chime.

### Changed
- A new look based on transit signs: the Overpass typeface, sign-style buttons, switches and choices drawn as stops on a line, redrawn icons and squarer corners.
- Every window has a dark sign header with its own icon and a close button, and Settings lists its pages as stops down the left side.
- Calmer colors: a quieter blue by default, with softer dark, light and status colors. The previous indigo is still in Settings.
- A new app icon, and the name in the top corner is set in Overpass without the color fade. Clicking it no longer does anything.
- File types use the same icons as the categories in the sidebar.
- Browser extension 0.1.13 has the same new look.

### Fixed
- Changing the theme or accent color no longer jumps at the end of the fade.
- A newly added download no longer overlaps the row or date heading below it while the list makes room.

## 0.4.3 (2026-12-24)

The line down the list now says more about each download, finished ones show how they went, and the right-click menu is shorter.

- A selected or hovered row, and a date heading, are now highlighted across the whole line, their mark on the trail included.
- File icons in the New download window, and the card that flies to the bin, are monochrome like those in the list.
- A download added from the New download window now draws a line down the trail from the Add button to its new row, then fades.
- Finished downloads now show how long they took and their average speed, in the space where the progress bar, speed and time left were.
- "Celebrate big downloads" now runs a green line up the trail to the Add button, in place of the confetti.
- A finished download's mark keeps turning while the file is still being checked, virus scanned or unpacked.
- An arrow at the top or foot of the trail shows that a download is running out of view; click it to go there.
- A failed download waiting to retry shows on its mark how much of the wait has passed.
- A download waiting for a set time shows on its mark how close the start is.
- New, off by default: a short, quiet sound when a download or a queue finishes (Settings).
- A shorter right-click menu: it leads with Open or Resume, keeps the copy actions under "Copy", and drops what doesn't apply to the download. Find duplicates and Keyboard shortcuts are still on Ctrl+K and F1.
- Fixed: an archive deleted after unpacking now reads "Unpacked" instead of "Moved or deleted", and opens the unpacked folder.
- Fixed: the average speed of short or often paused downloads is no longer overstated.

## 0.4.2 (2026-12-23)

Sturdier video downloads, a list that scrolls a row at a time, and video errors in your language.

- Browser extension 0.1.12: videos on youtu.be links are sent with your YouTube sign-in.
- "Check for updates" in Settings → Video now covers ffmpeg and Deno as well as yt-dlp. ffmpeg's download also keeps working when its current release series is dropped.
- Video error messages now appear in your language instead of English.
- A changed speed limit now applies to a video already downloading.
- Fixed: pausing the only download left in a queue no longer announces the queue as finished, or runs its "when done" action.
- Fixed: restarting a finished video downloads it again. It was reported as done without fetching anything, and a new video could pick up an older file of the same name.
- Videos now download into a folder of their own (downtrail-video-…) in the save folder, and move out when finished. Deleting an unfinished video with its files removes that folder.
- Fixed: resuming a video no longer counts the part already on disk as new traffic.
- Fixed: yt-dlp is no longer replaced or removed while a video is using it, and a failed update leaves the old copy whole.
- Fixed: pausing or cancelling a video also stops the programs yt-dlp started.
- Live streams are turned away, rather than downloading until the broadcast ends.
- Videos stopped by a busy server or a lost connection are now retried like other downloads.
- Fixed: sign-in cookies follow a video between a site's addresses, including youtu.be links (the browser add-on needs updating for those).
- The details panel can be dragged no taller than 280 px (it was more than half the window).
- The details panel no longer draws a line along its top, and the status bar draws its dividing line only while the panel is shut.
- The list scrolls in steps: one row or heading per wheel notch, gliding smoothly, and it comes to rest with a whole row at the top, or at the very end of the list, so no mark on the trail is cut in half.
- Fixed: the card that flies from New download to the list now starts on the button and lands on the new row's icon, and the row no longer slides in a second time after it.

## 0.4.1 (2026-12-23)

A new main window, "the trail", plus picking files out of a .zip before downloading it, finishing by a time, a download button on web video players, and a download engine that holds up better.

- New main window: one line runs from Add down the list to the speed. Each download has a mark on it that says its state by shape and colour; with the list sorted by date added, "Up next" and "Now" come before the dates. Running downloads are the strongest thing there, in the accent colour, and finished ones are quieter.
- The list shows "Added" beside the line and no Status column; only what the mark can't say (waiting, paused, a failure) is written under the name. Right-click the header to turn the column back on. One button appears on hover (pause, resume, open or locate); the rest is in the right-click menu and the details panel.
- The details panel is in three columns: the name and buttons, what the row doesn't show (link, folder, connections, resume, finish time, checksum, signature), and the speed graph.
- The speed graph shows the current speed and the span it covers, marks your speed limit with a dashed line and reads off any point you point at. A finished download with no curve left shows its average speed and time.
- The sidebar runs the full height, its sections fold, and its headings are in sentence case. The counts left the status bar, which now shows the speed, limit and time left.
- Choose files inside a remote .zip: when the server can send parts of a file, New download lists what is in the archive and downloads only the files you tick, each checked against the archive's CRC-32 and marked as from the internet.
- Finish by a time: give a download (right-click) or a queue a time to be done by. It holds the speed to just enough, lifts the hold if it falls behind, and says when the time can't be kept.
- Settings → Network: "Slow down while other apps use the network" (off by default).
- The details panel says who signed a finished program or installer, or that it is unsigned or was changed after signing.
- Right-click → Find duplicates and leftovers: same files twice, installers already run and archives already unpacked. Nothing is deleted without your tick and confirmation.
- Video thumbnails in New download, also for playlist rows (Settings → Video, on by default). With the video pack on, streams are saved as .mp4 instead of .ts.
- Search in Settings (Ctrl+F) finds a setting on any tab and shows it.
- A damaged download list is no longer read as empty and written over: it is kept aside, the backup copy is loaded, and Downtrail says so.
- A connection that stalls or falls far behind the others is restarted, and after a server refuses extra connections they are tried again later.
- Streams keep fetching while one piece is slow, a paused one no longer fetches its sound again, and downloading them no longer rewrites the whole history every two seconds.
- Animations that move things take a fixed time, so a row gliding a long way no longer jumps at the end.
- Browser extension 0.1.11: a "Download video" button beside video players, in the page's colours and never over the video (it can be turned off in the extension's settings). The popup shows the extension's version, and the popup and settings match the app.
- Fixed: speed limits under a few hundred KB/s were not held. Starting a download uses one connection fewer, and finishing one no longer risks a short freeze of the window.
- Fixed: at the smallest window size, the right-click menu, the queue dialog and the search box no longer run past the edge or over other buttons.

## 0.4.0 (2026-12-20)

Download video: streams from any page, and YouTube and other video sites through an optional video pack. Also a tidier New download dialog, sizes and a filter in the link list, .rar archives unpacked, and the browser extension in seven languages.

- Streams (HLS and DASH): paste or send the link to an `.m3u8` or `.mpd` playlist and Downtrail downloads it itself, as a normal row with its connections, speed limits, pause and resume. New download lists the qualities with an estimated size. Encrypted (AES-128) and fMP4 streams work, and HLS comes out as one `.ts` file. A live stream or a protected one (DRM) is refused in plain words. Nothing extra is needed.
- Video sites through an optional video pack (Settings → Video, off by default). Turning it on lists what will be fetched (yt-dlp, an LGPL build of ffmpeg and Deno, about 150 MB) and downloads nothing until you confirm; each file is checked against the SHA-256 its release publishes. Programs already on your PC are used instead of downloading them, or you can point to your own copy. While the pack is off nothing is downloaded or run, and turning it off keeps the programs until you choose Remove downloaded programs. Settings → About names them, with their licences and links, when it is on, and the privacy policy covers streams and the pack.
- Paste a YouTube, Vimeo or other video page link and New download shows the title, the length and the qualities with their sizes (MP4 preferred; audio only too), then the video becomes a row with progress, pause, resume, queues, speed limits and "When it finishes". yt-dlp's errors (private, removed, sign-in or age check, region, live event not started) come in plain words. With the pack off, a video site's link says so in one line, with a button that opens Settings → Video.
- Playlists and channels open as a list to tick, 200 at a time, with Load 200 more for the rest.
- New download is tidier: the link's card, the quality and the name come first, and "When it finishes", checksum, connections, start time and queue sit under a "More options" fold that says what is inside while it is shut (for example "8 connections · checksum set"). Save as and Save to take one line each, and the link box grows with the links you paste, up to four lines. The fold opens and closes on one smooth curve, with no jump at its end.
- Silent start checks the link first. With "Start downloads from the browser without asking" on, Downtrail asks the server before starting; a web page, an error or no answer opens New download with its warning instead of saving a page as a file.
- The link list shows each file's size as the server answers (only for rows you scroll to, four at a time), has a filter box (Ctrl+F; Esc clears it first) and marks links that are already in your downloads "Added before", unticked.
- Finished `.rar` archives (RAR 4 and 5) are unpacked with Windows' own tar, like the other formats, with the Mark of the Web kept. A multi-part or password-protected archive, or a Windows that can't read .rar, says so and the archive is kept.
- After an update, Downtrail says "Downtrail updated to 0.4.0" with a What's new button that opens the release notes. A fresh install shows nothing.
- Settings → Integration lists the browser extensions that connected (browser, version, when last seen) and tells you when a newer extension exists; with none connected it links to the Firefox add-on and the Chrome and Edge download.
- Settings → Network: when downloads pause on a metered connection or in battery saver, you choose from what size (all, 10 MB, 100 MB or 1 GB; default 100 MB). Smaller ones keep going.
- Browser extension 0.1.10: the popup lists the streams (HLS and DASH) a page loads, each with a Download button, and with the video pack on, "Send this page's video" sends the page's link for Downtrail to find the video. Chromium browsers hide that button on YouTube; Firefox shows it.
- Browser extension 0.1.9 speaks the app's languages: the popup, Options, the right-click menu and its notices are in English, Indonesian, Spanish, German, French, Simplified Chinese and Japanese, following the browser's language, with the app's own names for its settings and dialogs. Its text is easier to read in both light and dark mode (dim text, links and the Connected and Not running badges meet the contrast the app uses), every button and link shows a clear ring when reached with Tab, and the popup's Settings link can now be reached with Tab. While the app isn't running, the popup checks again every 2 seconds and turns live as soon as it starts. Options names the right-click menu items as they appear ("Download link with Downtrail", "Download media with Downtrail"), and its headings are in sentence case. The add-on is no longer offered on Firefox for Android, where it can't reach the app. Right-click selected text and choose "Download links in selection" to send the links inside it, written as links or as plain addresses, to the list.

## 0.3.8 (2026-12-12)

Let the browser open Downtrail and start downloads straight away, pick a page's links from a list, and get the real file from Google Drive, Dropbox and SharePoint links.

- The browser extension can open Downtrail when you send it a link and the app isn't running, then hands the link over as usual. The browser asks once before it opens the app. Downtrail sets this up for itself when it starts (a `downtrail:` link that carries no data), and the uninstaller removes it. Captured downloads never open the app: when it isn't running, the browser keeps them, as before.
- Start downloads from the browser without the New download dialog (Settings → Integration; off by default). One link sent by the extension starts right away, saved where the dialog would put it, with a "Started" notice whose Undo removes the download and its file. Several links, links sent by a web page or another program, and a link already in the list still open the dialog.
- Google Drive links to large files download the file instead of Drive's "can't scan this file for viruses" page. When Drive refuses (too many downloads of the file today, or it needs a sign-in), New download says so in plain words instead of saving that page.
- "Download all links on this page…" opens a list to pick from: a tick per link with its name and site, filters by type with counts, Select all and Select none. Space ticks the focused row and Ctrl+A ticks every link shown; Edit as text switches to the text box with the ticked links.
- New download warns when a link opens a web page instead of a file (often a sign-in or a "click here to download" page), so you can start the download in the browser instead. You can still add it.
- Dropbox share links and SharePoint or OneDrive for work links download the file instead of the preview page.
- Links a web page sends to Downtrail say so in New download ("Sent by a web page: example.com"). The page can't choose the cookies sent with them, and it can open the dialog at most once every 3 seconds.
- Browser extension 0.1.8: "Open Downtrail if it isn't running" (Options, on by default) and an Open Downtrail button in the popup when the app isn't running. "Download all links on this page" sends every file link on the page, with the types not in your list unticked, up to 1,000. The popup says "Started in Downtrail" when the app started a link right away.

## 0.3.7 (2026-12-12)

Move or copy several finished files at once, make your own categories, and let a queue put the PC to sleep when it's done.

- Move several finished files at once: select them and choose Move to folder… from the right-click menu. Like moving one, each file keeps its "from the internet" mark and nothing already in the folder is overwritten; files that couldn't move are named, with the reason.
- Copy file and Copy path in a finished file's right-click menu: paste the file itself into a folder, a mail or a chat, or its full path anywhere. With several selected, they go in the order the list shows them (Copy link too).
- Your own categories (Settings → General → Your categories): a name, its file types and a folder. Those file types leave the built-in categories, the category gets its place in the sidebar, and "Sort into folders by type" saves into its folder.
- A queue can put the PC to sleep or shut it down when it finishes (Queues → When it finishes), with the same countdown and Cancel as the tray's option.
- The details panel opens and closes on one smooth curve, and the list moves with it: no more slow crawl at the end and final snap when it closes, and the selected download stays in view above it when it opens.
- Placeholder text in fields (the link box, Save as, Settings) is dimmed, so it no longer looks like something already typed in.
- Settings → Network shows a speed limit typed in KB/s in MB/s as well ("24000 KB/s = 23.4 MB/s"), the unit the status bar uses.
- Ctrl+K "Resume all" resumes paused downloads, like the toolbar and tray buttons. "Retry failed" is still there for the failed ones.
- The logo effect in Settings → About takes about a third less processor time on fast screens (measured on a 144 Hz screen: from about 52% to about 32% of one core while it plays).
- The program no longer holds the folder paths of the PC it was built on, and is smaller: Downtrail.exe from 25.7 MB to 18.4 MB, the installer from 8.6 MB to 7.9 MB.
- Browser extension 0.1.7: files smaller than a size you set stay in the browser, listed file types too (Options → "Leave files smaller than"; off by default), and the popup can let just the next download stay in the browser (for two minutes, or until that download).

## 0.3.6 (2026-12-11)

Start a download at a time you choose, retry everything that failed in one go, and a quieter app when nothing is happening.

- Folding or unfolding a long date group (Older) no longer leaves the list blank for a few seconds.
- Idle processor use is far lower while a "more below" arrow is showing: it bobs for three seconds, then rests until you point at it.
- With a long history, checking for missing files takes much less work.
- Start a download at a set time: choose At a time in New download. If the PC was off then, it starts the next time Downtrail runs.
- Try every failed download again at once, from the status bar ("Retry 2 failed") or Ctrl+K.
- Open with… on a finished file shows Windows' own list of programs.
- Tab stays inside an open dialog instead of reaching the window behind it.
- The Download usage window scrolls when it doesn't fit, so its title and Done stay on screen at large interface sizes.
- New download and Keyboard shortcuts show a "more below" arrow when part of them is out of view.
- File and folder pickers open on top of Downtrail instead of landing behind it.
- A queue without its own speed limit offers "Custom", not "No limit" a second time.
- The logo keeps smooth edges while it moves during downloads, and starting or stopping no longer makes it jump.
- The stars behind the logo during downloads are brighter, and the app goes quiet within seconds of the last download ending.

## 0.3.5 (2026-12-11)

Look after finished files: rename or move them, see when one has gone missing, and keep downloads out of the way of full-screen games and presentations.

- Slider handles are solid upright rounded bars, matching the rounded shapes in the rest of the app.
- Moving through the list with the keyboard keeps the date heading (Today, Yesterday) in view when you reach the first download under it.
- The filter bar slides open and shut smoothly: the list no longer jumps a few pixels at the start and end, or shimmers while it moves.
- Rename or move a finished file from its right-click menu or with F2. The list entry follows it, the file keeps its "from the internet" mark, and nothing already there is overwritten.
- A finished file that has since been moved or deleted shows as Missing, with Locate… to point at it again and Download again.
- Downloads can slow down or pause during full-screen games and presentations (Settings → General → Downloading; off by default).
- Date groups and unfolding settings move in whole pixels, so their text no longer shimmers.
- The arrow that says the details panel's Connections or Log tab has more below no longer sits on top of a line.
- Small windows and large interface sizes: Settings and the keyboard shortcuts list shrink and scroll instead of running off the screen, the Connections table keeps all its columns, and the Spanish "starts at" label is no longer cut off.

## 0.3.4 (2026-12-10)

Tidier and steadier windows: dialogs open the same way every time without text shifting, Settings is grouped under headings, and closing to the tray leaves nothing on screen.

- Closing the window to the tray hides it completely. A small Downtrail title bar no longer shows in the bottom-left corner of the screen when the taskbar is set to hide itself.
- The faded edges of scrolling areas (Settings, the sidebar, the details panel) are clean: a sharp sliver of content no longer shows past them, and text fades out smoothly. Settings' fade is a little taller.
- The sidebar's rows sit a little closer together, so the queues at the bottom show in a small window without scrolling.
- When New download can't read a link's file info, it says why in plain words ("Couldn't reach the server") instead of a cut-off technical message, which is now in the tooltip.
- Notifications stay above the details panel instead of covering what it says.
- Settings → General is in six headed groups (App, Saving files, Downloading, When a download finishes, Notifications and list, Backup), with related settings next to each other. Appearance has headings too (Colors, Layout, Motion and effects).
- The arrow that says there's more below no longer sits on top of settings or sidebar rows: it has its own spot under them.
- Slider handles are solid round dots, so they no longer look like empty checkboxes.
- The last date under the Download usage chart ("Today") is no longer cut off.
- New installs start with the compact title bar. If you already use Downtrail, your setting stays as it is; it's in Settings → Appearance.
- A dialog grows out of the button you clicked the first time you open it, too, not only from the second time.
- Text no longer drops a pixel or two as Settings and other dialogs open, and labels on tabs, buttons and the sidebar sit centred in their boxes instead of slightly low.

## 0.3.3 (2026-12-09)

Safer long downloads and easier reading: the PC stays awake until downloads finish, a resume notices when the server's file changed, finished files carry Windows' "from the internet" mark, and text and buttons are readable in every theme.

- Easier to read in every theme and accent colour: status pills (Failed, Paused, Downloading), the grey and red text on a selected or hovered row, links and other accent-coloured text, and the labels on blue and red buttons now all reach at least 4.5:1 contrast. Some of these colours are a shade deeper or lighter than before.
- If animation effects are off in Windows (Settings → Accessibility → Visual effects), Downtrail turns Reduce motion on by itself, and Settings says why.
- Notifications can be reached from the keyboard (Shift+Tab), with a visible focus ring, and one that has focus doesn't time out. The sidebar's "more below" arrow shows a focus ring too.
- Empty values (no speed, no time left) show a short faint dash, and an unset speed limit in a queue or site rule says "No limit".
- Calmer motion: notifications slide in without overshooting, dialogs opened from the keyboard fade in place instead of also sliding up, and buttons no longer glow when you hover them.
- The PC doesn't go to sleep on its own while a download is running, so a long download left overnight finishes. The screen still turns off. Turn it off in Settings → General → Keep the PC awake while downloading.
- Resuming checks that the server still has the same file. If it changed while the download was stopped (a new version under the same link), the download starts over instead of mixing parts of both into a broken file, and its log says so. A server that only reports a different version tag for the same bytes keeps your progress.
- Finished downloads are marked as coming from the internet, as browsers do, so Windows SmartScreen and Office's Protected View check them before they run or open. Files unpacked from a marked archive get the mark too.

## 0.3.2 (2026-12-09)

Polish where things were cut off, stuck or unclear: the details panel says why a download isn't running and what to do when it failed, notifications keep their whole message, and a missing file fails at once instead of hanging on "Connecting".

- The warp starfield behind the logo has depth: far stars are small, dim and slow, near ones are bigger, brighter and faster, with a soft glow, and they pass in front of the far ones.
- A download's progress bar has rounded ends while it's running too, like a finished one, instead of square ones.
- Notifications no longer get stuck half-way in (and see-through) when the pointer is in the corner as they slide in; hovering one still keeps it on screen. A long message wraps to a second line instead of losing its end, such as the file name, and a failed download's notification keeps the reason on a line of its own under the name.
- The details panel's buttons no longer run into the numbers beside them: when they don't all fit (Retry and Refresh link… on a failed download), Folder and Copy link become square icon buttons in the same style, named on hover.
- A download that isn't running says why in the details panel, where its speed graph would be: waiting for a free slot, starting at a set time with its queue, waiting for its queue to be started, paused part-way, or not started yet. A failed one says what to do about it instead: get a fresh link from the site, retry (and whether it picks up where it stopped), or wait for the automatic retry.
- A download that has never started offers Start rather than Resume, in the details panel, the list's menu and its tooltip.
- Retrying a download whose file is gone (404) or whose link is refused (403) fails right away, instead of sitting on "Connecting" for about 25 seconds while it asked again; a link that stops working part-way through isn't asked five more times either.
- When the sidebar has more than fits (queues below the bottom), its edge fades and a round arrow scrolls to them, as in Settings.
- In a narrow window the search box says "Search" instead of a cut-off "Search dc…".

## 0.3.1 (2026-12-09)

Smoother all round: things fold, slide and fade instead of jumping, and a few controls show up only when they can do something.

- Smoother filter bar: it slides open and closed instead of popping in, and its controls are one set of matching pills. Size and Added are compact dropdowns that light up in your accent colour when set, the site box has its own clear button, Enter in the view name saves the view, and on a narrow window the saved-view controls move to a second row instead of overlapping the filters.
- Smoother motion throughout: options that appear with a switch (Start minimized, folder names, speed limits) fold open and shut instead of making everything below jump, and so do the New download dialog's notes (a site rule in use, a duplicate, a file already there, the checksum status). Rule cards fold in when added and out when removed, the Tags and Views sections fold into the sidebar, and the usage card slides into place.
- Switching what you see fades instead of swapping in one frame: the list when you pick another view, the details panel when you select another download or tab, and the empty-list message when nothing is left to show.
- Date groups fold like a drawer: the rows slide up under the heading ("Yesterday", "This week") and the groups below follow them, instead of the rows vanishing and the headings jumping ahead.
- The command palette (Ctrl+K) fades out when it closes and its highlight slides from row to row; the usage chart's hover card glides from bar to bar and fades in and out, its average line moves to its new height when you change the range, and the lists below fade in with it. Menus, dropdowns and tooltips now follow Settings → Appearance → animation speed and Reduce motion too.
- A keyboard button in the top bar opens the keyboard shortcuts (F1 and `?` still work too). The list itself is wider and in two columns, so it's about half as tall, and every shortcut is drawn as the keys to press instead of text like "Ctrl+K".
- Settings is wider, and its tabs are sized to their labels, so "Appearance" and "Integration" (and longer translations) are no longer squeezed; if a language still doesn't fit, the tabs drop their icons rather than cut words.
- The queue button in the top bar only shows up when it can do something (the queue is running or has downloads waiting) and says what it will do: "Start queue · 3" or "Stop queue". Hovering a queue in the sidebar shows a start/stop button in place of its count, and the command palette (Ctrl+K) can start or stop any queue.
- The usage card at the bottom of the sidebar is always there now, not only in a tall window: when the sidebar is full it shrinks to one line (today's amount and the week's bars), and in a narrow window it's a small chart button whose tooltip gives today's and this month's amounts.

## 0.3.0 (2026-12-08)

**ByteRush is now Downtrail.** Two other download managers already used the name ByteRush, so it has a name of its own. Updating keeps everything: your download list, settings, queues and Start with Windows move over by themselves, a taskbar pin keeps working, and the browser extension you have keeps connecting.

- New name everywhere: the window, tray, notifications, installer (`Downtrail-<version>-setup-x64.exe`), program (`Downtrail.exe`), Send to entry, the browser extension and its store listing.
- Calmer colours: the sidebar's icons are one quiet grey (your accent colour marks the selected one), and the wordmark is "Down" with "trail" in your accent colour, so it follows the accent you choose in Settings. Colour is kept where it means something: progress, the live dot, status badges and the logo.
- **Delete to the Recycle Bin**: "Delete with file" now moves files to the Recycle Bin, so a mistake can be undone from Windows. Settings → General → *Delete files permanently* brings back the old behaviour.
- **Links from a range**: a link like `https://example.com/photo[001-120].jpg` (or `[a-z]`) becomes all 120 links in the New download dialog, which says how many (up to 1,000 at once).
- **File name templates**: Settings → General → *File name template* names new downloads you don't name yourself, from `{name}`, `{ext}`, `{date}`, `{site}` and `{n}` (a counter), e.g. "2026-12-08 example.com 001.jpg". The New download dialog previews it.
- **More in the usage page**: for the period shown, the top sites (with their average speed), the file types, and the hours of the day you download most.
- **Tags**: tag downloads ("work", "course") from the right-click menu (Tags → tick one, or type a new one). Tags get their own sidebar section with counts, show in the details panel, and search finds them (`#work` looks for the tag only).
- **Filters and saved views**: the funnel button next to the search box opens a filter bar: size, when it was added, and site. They combine with the sidebar and search, and **Save view** keeps the whole combination in the sidebar under a name ("Big videos this month").
- **The line under the logo is about a file now**: when idle, the last download that finished ("Last: report.pdf · 5 min ago"; click opens it, Ctrl+click shows it in the list); while downloading, the one that will finish next with its percentage, or "+2 more"; when one fails, "Failed: name" for a few seconds. It used to repeat what the status bar and the usage card already show.
- **Warp starfield**: behind the logo and wordmark, stars fly out of the arrow while you download, stretching into streaks as the speed goes up, and every connection a download opens adds more of them. It replaces the speed graph there (the details panel keeps its graph); nothing moves when idle, and Reduce motion keeps it still.
- **Command palette (Ctrl+K)**: one box for everything. Type part of a command ("pause all", "settings"), a place ("night" for the Night downloads queue, a category, a tag or a saved view), a theme ("theme midnight") or a file name, then press Enter. Commands show their shortcut, and the usage page is in there too.
- **Site rules**: Settings → Rules gives a website its own folder, number of connections, speed limit and queue. The New download dialog uses them and says so ("Rule for github.com in use", with a way to not use it), for links you paste and links from the browser.
- **Saved logins**: a rule can hold a username and password for a site that needs one (HTTP or FTP). The password is kept in Windows Credential Manager, never in Downtrail's files, and only goes to that site; a download refused for lack of a login now says where to add one.
- **When it finishes**: the New download dialog can open the file, show it in its folder, or run your own command once it's done. The command is set in Settings → General (with `{file}`, `{folder}` and `{name}`) and only runs if you allow commands there.
- Browser extension: needs Firefox 140 or newer (Firefox for Android 142). The data-collection declaration that Firefox Add-ons requires is only understood from those versions, and Firefox 128 ESR is no longer supported. Chrome, Edge and other Chromium browsers are unaffected.

## 0.2.9 (2026-12-04)

- Opening the details panel no longer hides the selected download: the list now scrolls with the panel as it slides up (or as you drag its edge higher), so the row stays in view.

- Details panel, tidied: Info, Connections and Log now head the area they switch; a line beside the status says the size and when it finished (or how far it has got); finished files show their own icon, the time they finished and were added, and a short summary where the empty speed graph was; the graph's number is labelled as the peak; long links and paths are shortened in the middle so the file name stays visible (hover for the full text); Copy link is a proper button; empty Connections and Log tabs say so in the middle, with an icon; and the Connections list shows when there are more parts below.

- Faster with a long history: the download list no longer checks every download on every frame to find what changed. With 30,000 downloads, the app's work per frame drops from 1.5–2.7 ms to 0.9–1.5 ms, and CPU in the background while downloading from about 10% to 6% of a core.

- A download you add scrolls into view: if the list was scrolled away from where it lands, it now comes to the new row (unless the current filter or search hides it).
- Errors in plain words: "The file isn't on the server any more (404)", "The server refused it; the link may have expired (403)", "Couldn't reach the server" and so on, in the list, the details panel and notifications. The server's own message is still in the Log tab and on hover, and a refused or missing file offers **Refresh link…** in the details panel.
- A download waiting in a scheduled queue says when it starts ("Starts 02:00") instead of "Ready".
- The right-click menu leaves out what can never apply: no Resume or Refresh link on a finished file, no checksum items when there's no checksum. Items that will apply later (Open file while downloading) still show greyed out.
- Settings tabs have icons, drawn like the sidebar's.
- Details panel: the "more below" arrow sits at the right edge of the Connections list instead of over the Progress column, the Log tab gets the same arrow when you've scrolled up, and a finished download shows how many connections it used ("8") rather than "8 max".

## 0.2.8 (2026-12-04)

- The logo is smooth at every size: at rest it's the app icon's artwork scaled down with a proper filter (the drawn version had stepped edges, most visibly on the arrow), and it hands over to the animated drawing while downloading.
- **From the dialog to the list in one motion**: clicking Download or Add to queue sends a small card with the file's icon and name from the button to the new download's place in the list, and the row slides in as it lands (up to six, one after another, for several links). Reduce motion turns it off.
- New download: a long link no longer makes the dialog taller until its buttons drop off the bottom of the window. Each link stays on one line (scroll sideways to see the rest), the field shows up to four links, and in a short window the fields scroll while Cancel, Add to queue and Download stay in view.

- Icons and text line up across the app: labels are centred on their letters' visible height rather than the font's box, which sat them a pixel or two low beside icons in the sidebar, buttons, menus and the status bar.
- The right-click menu and the details panel's buttons use drawn icons in place of emoji, which sat high and didn't all fit their actions ("Show log" had a tag, "Copy link" a pencil). Delete with file has a bin in red.
- Icons react to the pointer: a small gesture on hover (the chain links part, the pencil tilts, the keyboard's keys press in turn), and a slight press and spring-back when clicked, on buttons, menu items and sidebar items. Reduce motion turns it off.
- The speed graph is back behind the logo and wordmark, across the whole brand area, and smoother: a curve rather than straight segments, in the brand's colours, fading in from the logo, kept low enough that the text stays clear, with a small dot at its live end.
- Lighter while downloading on high-refresh monitors: the window is meant to redraw at most 60 times a second for live progress, but the status bar's speed readout (whenever its width changed with the digits) and a toast's countdown bar kept it at the display's full rate, 90 to 120 frames a second on a 120 Hz screen. Both now follow the 60 fps pace; a toast still slides in and out at full smoothness.
- Browser extension: no more "Cannot create item with duplicate id" errors on the extensions page in some Chromium browsers (seen in Helium), where the right-click menu could be set up twice at once.
- Settings, tidied: every setting is headed in one style, toggles, buttons and fields share one right edge, the choice controls span the full width, and speed limits read "5 MB/s" rather than "5120 KB/s" (typing "5 MB" works too).
- Settings shows when a tab has more below: the edge fades out and a small round arrow appears at the bottom; click it to scroll down a page. The top edge fades once you've scrolled.

## 0.2.7 (2026-12-04)

**Top bar**
- The speed graph beside the logo now sits right of the wordmark, above the status line, so it never runs under the text.
- The toolbar's controls share one height, so the resume/pause/remove group lines up with Add and the other buttons.
- With nothing selected, ▶ and ❚❚ act on everything (**Resume all**, **Pause all**) instead of sitting greyed out.
- The queue button shows its queue's name ("Main queue"), folding to the icon when the window is narrow.
- The search box shows a faint **Ctrl+F** when empty, and how many downloads match ("3 of 120") while you type.
- New shortcuts: **Ctrl+D** shows or hides the details panel, **Ctrl+Q** opens Queues. Both are in their tooltips and the F1 list.
- The buttons on the right are in a clearer order: the details-panel toggle beside the search box, then Queues and Settings at the end.

**Sidebar**
- Library, category and queue icons are drawn to match the toolbar's: one size and line weight, each in its colour, with a small hover motion.
- A count of zero fades away (the selected item keeps its count).
- A **+** next to QUEUES makes a new queue and opens it in Queues.
- Queues say what they're doing under their name: "Running · 2 of 3", "Starts 02:00" or "Limit 512 KB/s".
- Drag downloads onto a queue in the sidebar to move them there; it lights up while you hover it. Finished downloads still drag out to Explorer, once the pointer leaves the window.
- Arrow keys move between sidebar items and Enter or Space opens one.
- When there's room, a small card at the bottom shows today's and this month's downloads over a week of bars, and opens the usage page.

## 0.2.6 (2026-12-02)

**Eye candy** (each plays once, or only while downloading; Reduce motion turns them off)
- **Play/pause morph**: a download's quick pause/resume button folds its ▶ into ❚❚ and back instead of swapping icons.
- **Dialogs grow from where you clicked**: New download grows out of the Add button, Settings out of the gear, and so on, and shrinks back into it. Opened from the keyboard, they still open from the centre.
- **Checksum stamp**: when a check finishes, the ✔ stamps onto the row with a small overshoot and a ring that spreads and fades; a mismatch line shakes once.
- **All done**: when the last running download finishes, the logo hops once and a green ring spreads from it.
- **New best**: when your total speed beats its best (held for 2 seconds, above 1 MB/s), "New best: 48 MB/s" glints next to the speed in the status bar. The best is remembered.
- **Progress ring**: while downloads run, a thin ring around the sidebar's Downloading icon fills with their overall progress.
- **Into the bin**: removed downloads fly in an arc into the toolbar's bin, whose lid bumps as they land.
- **Drag-out picture**: dragging a finished download out to Explorer or the desktop shows its Windows icon under the pointer (two stacked for several files).

- Removing a download no longer makes the rows below it jump for a moment as the "Removed" notification appears.

## 0.2.5 (2026-12-02)

- **FTP downloads**: `ftp://` links work like web links: size and resume are checked first, and the file comes over several connections when the server allows it (fewer if it limits connections). Logins in the link (`ftp://user:password@host/…`) are used; otherwise it logs in anonymously.
- **More archives unpacked**: Settings → Unpack archives now handles `.7z`, `.tar` and `.tar.gz` too, with the same rule that nothing is written outside the new folder. A new option deletes the archive once it was unpacked.
- **Retry countdown**: a failed download waiting to be tried again says "Retrying in 3 min" under its name, and the status bar counts them ("2 retrying soon"; click to see them).
- **Download the video a page plays** (browser extension 0.1.4): the popup lists the video files the page plays, also inside embedded players, each with a Download button. Video streamed in pieces (HLS/DASH) isn't supported yet, and the popup says so.
- **Queue limits show**: while a queue's speed limit is slowing its downloads, the status bar says so ("Night downloads: 512 KB/s"), and pointing at the queue in the sidebar shows its limit.
- **Screen readers, part 3**: text fields, sliders and number boxes (the New download dialog, Settings, Queues, the search box, times of day) now have names, tied to their visible labels. Found with a check of what Narrator and NVDA get from every screen.
- A retry planned before ByteRush closed is now kept across more than one restart.

## 0.2.4 (2026-12-01)

- **Retry failed downloads** (Settings → General, on by default): a download stopped by a server error (5xx, rate limited) tries again after 2, 5 and 10 minutes, up to 3 times. The notification says when, each attempt is in the download's Log, and a planned retry still happens after ByteRush is closed and opened again. Starting or pausing it yourself cancels the plan.
- **Speed limit per queue** (Queues): one limit shared by all of the queue's running downloads, so a big overnight queue can stay slow while other downloads run at full speed. It applies at once to downloads already running.
- **The Log is kept**: unfinished and failed downloads keep the last 50 lines of their Log when ByteRush closes, so you can still see why something failed yesterday. Finished downloads don't keep theirs.
- **Show log**: failure notifications and every download's right-click menu open the details panel on that download's Log.
- **Check file again** and **Copy checksum** (right-click a finished download that has a checksum): hash the file again, for example after copying it back from a backup, or copy the expected hash.
- The Log tab's times now sit on the same line as their messages.
- The details panel remembers its last tab (Info, Connections, Log), and the Log now also notes checksums found in the server's headers or handed over from the New download dialog.
- **Selection bar**: with several downloads selected, a bar rises from the bottom of the list with how many and their total size, and Resume, Pause, Move to queue and Remove for all of them.
- **Search highlights the match**: while you search, the matching part of each file name is highlighted.
- **Clear list moved to the toolbar**: in the Completed view a toolbar button clears the list (files stay on disk; Undo on the notification). The bar above the column headers is gone, so the list no longer jumps down when you open that view.
- **Date headings in the list**: sorted by date added, downloads are grouped under Today, Yesterday, Earlier this week and Older. Click a heading to fold that group away; it stays folded next time.
- **Real file icons**: finished downloads show the icon Windows uses for them (your PDF reader's for a .pdf, an installer's own icon), instead of only the category mark.
- **Unpack zip files** (Settings → General, off by default): a finished .zip is unpacked into a folder named after it, with a notification that opens it. The zip is kept; a zip whose checksum doesn't match isn't unpacked, and nothing is ever written outside the new folder.
- **Taskbar preview buttons**: point at ByteRush on the taskbar for **Pause all** and **Resume all** under its preview, without opening the window.
- **Taskbar right-click menu**: right-click ByteRush on the taskbar or in Start for **New download**, **Download the copied link** and **Open downloads folder**. They work whether ByteRush is open or not.
- **Checksums for "Download all links"** (browser extension 0.1.3): the extension now finds the checksum the page shows for each link, not only for single links, and the New download dialog's downloads are checked against them. A hash it can't tie to one file (several next to it, or one shared by two links) isn't used.
- **Screen readers, part 2**: the details panel (name and status, link, save location, size, speed, time left, connections, checksum result, each part on the Connections tab), the New download dialog's file card, theme choices, the queue list and the sidebar headings now have names. Notifications are read aloud when they appear (errors straight away), without moving the focus.

## 0.2.3 (2026-12-01)

- **Checksums found automatically** (Settings → General, on by default): when you add a download, ByteRush looks for the checksum its site publishes (in the server's headers, in checksum files such as `SHA256SUMS` or `file.iso.sha256` next to the download, or GitHub's SHA-256 for release assets) and checks the finished file against it. The New download dialog fills it in and says where it came from. A hash is only used when it clearly belongs to the file, and the lookups go only to the download's own server (and GitHub), without your cookies.
- **Checksums from the download page** (browser extension 0.1.2): when you send one link from a page that shows its hash next to the link or on a line naming the file, the New download dialog fills it in ("SHA-256 from the download page"). Only that hash is sent to ByteRush; if the page lists several and it can't tell which is this file's, nothing is used.
- **Speed limit at set times** (Settings → Network): a limit for certain hours and days, for example while you work. With the overall limit on too, the lower one applies; the status bar says "limit 2 MB/s until 18:00".
- **Folder names for sort by type** (Settings → General): name the Video, Music, Documents… folders yourself, for example "Videos".
- **Details panel tabs**: **Connections** lists each part (range, progress, state) and **Log** shows what happened to the download this session: when it started, how it was split, retries and their errors, throttling, checksum and virus-scan results.
- **Portable mode**: an empty file named `portable` next to `ByteRush.exe` keeps all data in a `data` folder beside it, for USB sticks. Settings → About says when it's on.
- **Screen readers**: the list rows ("file, status, 45%"), toolbar, sidebar, status bar, settings switches and choices, and notification buttons now have names and states for Narrator and NVDA.
- Saving is lighter with a long history: while downloads run, only their progress is written (to a small separate file) every 15 s instead of the whole list, and looking up a download no longer scans the list.
- **Checksum results stay visible**: finished downloads show "✔ SHA-256 verified" or "Checksum doesn't match" under their name, and the details panel shows what the file was checked against (hover for the expected hash). A mismatch notification explains where the expected checksum came from and offers **Download again** and **Delete with file**.

## 0.2.2 (2026-11-30)

- **Resume when the connection is back** (Settings → General, on by default): downloads that stopped because the network went away continue on their own once their server is reachable again.
- **Disk-full guard**: downloads pause, with a notification, when their drive gets down to its last 300 MB, instead of failing halfway through a write.
- **On a metered connection** and **On battery power** (Settings → General): keep going, slow down to 1 MB/s, or pause. Paused downloads continue when the connection or power changes back, and the status bar shows when this is in effect.
- **Speed limit per download**: right-click a download → Speed limit (256 KB/s to 10 MB/s, or none). It applies straight away and is remembered.
- **When a file already exists**: the New download dialog says so and lets you keep both (the new one is renamed) or replace it; Settings → General sets the default.
- **Command line and Send to**: `ByteRush.exe --add <link>`, plain links, or files holding links (`.url` shortcuts, `.txt` lists) open in the New download dialog, in the ByteRush that's already running if there is one. The installer adds ByteRush to Explorer's **Send to** menu.
- **Export and import** (Settings → General): one file with your download list, queues and settings, to keep as a backup or move to another PC. Importing skips downloads you already have.
- **Scan finished downloads** (Settings → General, off by default): Microsoft Defender checks each finished file and warns you if it finds a threat.

## 0.2.1 (2026-11-30)

- Narrowing the window no longer makes list columns vanish: they fold away smoothly (and come back when it widens).
- Status bar items (time left, free space, the next scheduled queue, "Then: shut down", the speed-limit badge) fade in and out instead of popping, and neighbours glide into place.
- Download progress stays more fluid when ByteRush isn't the active window (30 instead of 20 updates a second).
- **Much faster downloads from many sites**: on servers that use HTTP/2 (GitHub, most CDNs, Cloudflare-hosted sites), all of a download's connections used to share one connection, so it was no faster than a browser. Each connection is now really separate: a 57 MB file from GitHub took 12–16 s instead of 75 s in our test.
- No more stall at the start of big downloads: Windows used to fill the new file with zeros up to where each connection starts writing (about 1.7 s for a 4 GB file on a fast SSD, much longer on a hard drive, and twice the disk writes). Files are now created without that, and are ordinary files once complete.
- Received data is written in bigger pieces (every 256 KB or 150 ms) instead of one small write per network packet, without holding up other downloads while the disk is busy.
- When one connection lags at the end of a download, a free connection now takes over half of what it has left, so the last part no longer holds everything up.
- Fixed: ByteRush couldn't start on PCs without a usable graphics driver for Vulkan, such as virtual machines, some remote desktop sessions and older graphics cards. It now uses Direct3D 12 there, including Windows' built-in software renderer, and if a renderer still fails to start, ByteRush tries the next one by itself instead of closing. `BYTERUSH_SOFTWARE=1` forces the software renderer (for broken graphics drivers).

## 0.2.0 (2026-11-30)

**Status bar**
- Click the speed to set or remove a speed limit (No limit, 1/5/10/25 MB/s or your own); while one is on, a "limit 5 MB/s" badge shows next to the speed.
- Click "3 active", "1 queued" or "4 completed" to jump to that view. The numbers roll when they change.
- A thin progress line along the top of the bar shows all running downloads together, with "about 4 min left".
- Shows what's coming: "Then: shut down ✕" when an action is set for when downloads finish (click to cancel) and "“Main queue” starts 22:00" for the next scheduled queue.
- Free space on the download folder's drive, amber when the remaining downloads wouldn't fit (click to open the folder).
- The browser integration status explains itself on hover (port, whether the extension has connected), opens its settings on click, and retries after an error.
- In narrow windows the counts shrink to icons and the integration status to its dot.

**Eye candy** (all play once or only while downloading; Reduce motion turns them off)
- A finished download gets a soft green sweep across its row and a check that pops onto its icon; the sidebar count bumps.
- Running downloads' progress bars use ByteRush's violet-to-cyan gradient.
- New downloads slide into the list with a highlight that fades.
- A badge on the taskbar button shows how many downloads are running.
- Dragging links over the window: a marching border, a bouncing logo, and "Drop to download 5 links".
- Changing the theme or accent colour sends a ripple out from where you clicked.
- The logo drops in when ByteRush starts.
- Details panel: the speed graph's line takes the brand gradient with a soft glow at the live point; connection-map parts are coloured by position and flash as each one completes.
- Optional (Settings → Appearance): a little confetti when a download over 1 GB or a whole queue finishes.

## 0.1.9 (2026-11-30)

- Every view has its own empty state: Downloading, Completed, Unfinished, each category and queue, and searches with no results (with **Clear search**).
- The right-click menu keeps every item in place (greyed out when it doesn't apply), shows each item's shortcut, and groups related items.
- New shortcuts: **Ctrl+F** search, **Ctrl+C** copy link, **Ctrl+,** settings. **F1** (or **?**) shows all keyboard shortcuts.
- When several downloads finish close together, one notification says "3 downloads finished" with **Show**, instead of a stack.
- Text sizes follow Windows 11's type scale, and spacing is more even.
- Better contrast: secondary and faint text, and the green, amber and red status colours, are readable on every theme (WCAG AA), notably on Daylight, Paper and Frost.
- Narrow windows: below 900 px wide the sidebar folds to icons (names on hover), and the list drops the least important columns first.
- The details panel can be resized by dragging its top edge (double-click to reset); the speed graph grows with it.
- Thin scrollbars that appear when you point at a list, like Windows 11's.
- Download usage page: last 7 days, 30 days or 12 months, with daily or monthly averages, gridlines, an average line, and a card for the bar you point at.
- Icons respond when you point at them: the bin's lid lifts, the gear turns, the arrow leaves the box, the folder opens, play leans forward, the details-panel icon rises. One short motion each, nothing that keeps running, and none with Reduce motion on.
- Uses much less memory: about 190 MB instead of 340 MB with the window open (Task Manager), and almost none while minimized or in the tray. On laptops with two graphics chips, ByteRush now uses the integrated one, so the dedicated GPU can stay asleep (better battery life). Fonts are read from disk as needed instead of copied into memory.

## 0.1.8 (2026-11-30)

- Fixed: ByteRush could crash on start, before its window opened, with some AMD graphics drivers (seen with the November 2026 AMD driver). It no longer touches the OpenGL driver unless it has to.
- **Update now** (Settings → About, and on the "new version" notification): downloads the installer, checks it against the release's SHA-256 checksums, and installs it; ByteRush restarts on the new version. Portable copies still open the release page.
- **When downloads finish** (tray menu): do nothing, sleep, or shut down. A notification gives 30 seconds to cancel; it runs once, then goes back to doing nothing.
- **Checksum** field in the New download dialog (SHA-256, SHA-512, SHA-1 or MD5): the file is checked when it finishes, with a notification saying whether it matches.
- **Changelog** in Settings → About: the latest releases' notes, loaded from GitHub when you open it.

## 0.1.7 (2026-11-29)

- **Update check**: ByteRush tells you when a new version is out (a notification with a Download button, and Settings → About). It asks GitHub once at start and once a day; nothing about you is sent. Switch it off in Settings → About, or check by hand there.
- Adding a link that is already in your list says so ("Already in your list: …"), with **Show** to jump to it.
- The tray icon's menu has **Pause all**, **Resume all** and **Recent downloads** (the last three finished files; click one to open it).
- **Interface size** (Settings → Appearance, 70–160%), also with Ctrl + / Ctrl − / Ctrl 0. Remembered.
- **Download usage** page: click the line under the logo for today, this month, the last 30 days and a day-by-day chart.
- Browser extension 0.1.1: fixed "Unchecked runtime.lastError: Download must be in progress" on the extension's error page in Chromium browsers (seen in Helium), when a download was cancelled or stopped before the extension handled it. Downloads ByteRush takes over are now cancelled before the browser starts saving them, so with "Ask where to save each file" on, no Save As dialog flashes up for them.

## 0.1.6 (2026-11-29)

- Under the ByteRush logo: what's downloading and how fast, or, when idle, how much you downloaded today and this month (one at a time). The amounts are counted on this PC and kept for about a year.
- A faint graph of the total download speed over the last 30 seconds runs behind the logo while downloading, and fades away when it stops.
- **Sort into folders by type** (Settings → General): new downloads go into Video, Music, Documents, Programs, Compressed or Images subfolders of the download folder (other files stay in the folder itself). The New download dialog says which folder; choosing a different folder there still wins.

## 0.1.5 (2026-11-29)

- The window reopens where you left it: same size, position and maximized state (if that monitor is still connected).
- Accent colour **Windows accent** (Settings → Appearance) follows the colour set in Windows, including when you change it there, with readable dark text on light accents.
- **Clear list** above the Completed view removes finished downloads from the list (files stay; Undo on the notification), and Settings → General can remove them automatically after a day, a week or a month.
- First run: the empty list shows a short, optional setup: browser extension (shows when it's connected), download folder and Start with Windows.
- The status bar's text, speed arrow and separators sit on one line, and the text after the speed glides instead of jumping when the speed changes width.
- **Refresh link…** (right-click a stopped or failed download): give it a new link when the old one expired. If the new link is the same file, the download continues from where it stopped; if not, ByteRush says why and offers to start over.
- Drag finished downloads out of ByteRush into Explorer, chat apps or editors (files are copied, never moved).
- Optional (Settings → General): when you copy a link to a file in another app, a notification offers to download it.
- List columns: drag a header's edge to resize, drag a header to reorder, right-click the header to show or hide columns or reset them. Your layout is remembered.
- **Compact list** (Settings → Appearance): one-line rows, so more downloads fit on screen.
- Better contrast: text on light accent colours (emerald, sunset, cyan, light Windows accents) is now dark instead of white.

## 0.1.4 (2026-11-29)

- The tray icon's tooltip shows the download status, for example "2 downloading · 45% · 3.2 MB/s", and keeps updating while ByteRush is in the tray. Screen readers read it on the icon.
- Easter egg: click the ByteRush logo in the top-left corner.
- Fixed: if another program (Task Manager, a window tool) restored ByteRush's window while it was in the tray, the window came back without its taskbar button and the close button stopped working.
- Smoother on high-refresh screens: transitions (hover, dialogs, panels, notifications) now run at your display's refresh rate (120/144 Hz) instead of 60 fps. Download progress stays at 60 fps to keep CPU use low, and the empty-list animation uses half the frames it did.
- The interface uses Windows' own font (Segoe UI Variable on Windows 11, Segoe UI on Windows 10).
- Download progress on the taskbar button.
- Removing downloads is instant, with **Undo** on the notification, instead of a confirmation dialog. Files are kept; **Delete with file…** (or Shift+Delete) still asks first.
- Pause/resume (or open), show in folder and remove buttons appear when you hover a download.
- Drag links from your browser, selected text with links, internet shortcuts (.url) or text files of links onto the window to download them.
- "Download complete" notifications, in the app and in Windows, have **Open** and **Show in folder** buttons. Hovering an in-app notification pauses its countdown, and clicking one no longer clicks what is underneath.
- Progress percentages, speeds and downloaded sizes ease to their new values instead of jumping.
- Keyboard navigation: arrow keys, Home/End and Page Up/Down move through the list (Shift extends the selection), Enter opens or pauses/resumes, and controls reached with Tab show a focus outline.

## 0.1.3 (2026-11-29)

- **About** page in Settings: version, links (website, problem reports, privacy policy), the MIT license, credits and the third-party licenses (`THIRD-PARTY-LICENSES.txt`, now shipped with the app).
- Compact title bar: the window has rounded corners on Windows 11, with a border in the theme's colour, matching the app's panels and controls.
- The minimize, maximize and close buttons now use Windows 11's glyph size (10 px); they were half that.

## 0.1.2 (2026-11-29)

- **Start with Windows** (Settings → General): opens ByteRush when you sign in, so scheduled queues run and browser links are caught from the start. With **Start minimized** (on by default) it starts quietly in the tray, without showing its window or a taskbar button. It also appears in Task Manager's Startup apps, and switching it off there is respected. The uninstaller removes it.
- Fixed: choosing **Quit** from the tray icon's menu made ByteRush crash while exiting (Windows logged an application error). Your download list was saved first, so nothing was lost.

## 0.1.1 (2026-11-29)

- Windows installer (`ByteRush-<version>-setup-x64.exe`): per-user install without admin rights, Start menu and optional desktop shortcut, 7 languages, light and dark mode, clean upgrade and uninstall.
- Only one copy of ByteRush runs at a time. Starting it again brings the open window to the front, even from the tray, instead of starting a second copy that would overwrite the first one's download list.
- ByteRush now saves its state when Windows shuts down or signs out, and when an installer closes it. Before, up to 15 seconds of download progress could be lost.

## 0.1.0 (2026-11-29)

First release.

### App (Windows)
- Multi-connection downloads (up to 32 parts) with dynamic segment splitting, pause/resume that survives restarts, per-connection retries, and automatic fallback for servers without range support.
- Rate-limit aware: on `429`/`503` the app uses fewer connections instead of failing.
- Browser sessions: links sent from the extension download with the page's cookies, referrer and user agent; if a server rejects the browser headers, the app retries with only the cookie. Cookies are removed from saved state when a download finishes.
- Queues with a per-queue concurrency limit and a scheduler (start/stop time, weekdays); global speed limit.
- Categories, search, sortable columns, a details panel with a live speed graph and connection map.
- Animated interface: 8 themes plus *Follow system*, 6 accent colours, optional compact title bar with built-in window controls, reduce-motion and animation-speed settings.
- English, Bahasa Indonesia, Español, Deutsch, Français, 简体中文 and 日本語.
- System tray: the first close asks whether to minimize to the tray or quit (remembered, changeable in Settings). Windows desktop notifications when downloads finish or fail while ByteRush isn't in front.
- Stays fast with long histories (tested with 30,000 downloads); near-zero CPU when idle, minimized or in the tray.

### Browser extension (Chrome, Edge, Firefox)
- Captures matching downloads and hands them to the app; the browser keeps the download if the app isn't running.
- Right-click actions for links, media and "all links on this page"; toolbar popup with status, capture switch and link sending.
