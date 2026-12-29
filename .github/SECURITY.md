# Security policy

## Supported versions

Fixes go into the next release. Only the [latest release](https://github.com/smirsyad/downtrail/releases/latest) is supported, so please check that the problem is still there.

## Report a vulnerability

Use the [private report form](https://github.com/smirsyad/downtrail/security/advisories/new). Please don't open a public issue.

Include the version, your Windows, browser or Android version, the steps to reproduce and what someone could do with the problem. Leave out real cookies, passwords and private links.

Downtrail is maintained by one person. Expect a first reply within about a week.

## What is in scope

- The local endpoint the app opens for the browser extension and command line
- The phone remote: pairing, its encrypted connection and what a paired phone can do
- The browser extension, including what it sends to the app
- Checksum verification, the updater and the installer
- Saved site logins and cookies

Problems in yt-dlp, a browser or Windows itself should go to those projects.

## Checking a download

Releases are not code-signed. Each release lists a `SHA256SUMS` file; [how to check it](https://smirsyad.github.io/downtrail/verify-download-checksum.html).
