/* Shared helpers for the Downtrail extension (background, popup and options pages). */
"use strict";

const BR = {
  DEFAULTS: {
    port: 15160,
    capture: true,
    sendCookies: true,
    extensions:
      "zip rar 7z tar gz tgz bz2 xz zst iso img exe msi msix apk dmg pkg deb rpm appimage " +
      "mp4 mkv avi mov wmv webm m4v flv mp3 flac wav m4a aac ogg opus pdf epub torrent bin",
    largerThanMB: 25,
    // Files smaller than this stay in the browser, listed types too (0: no lower limit).
    smallerThanMB: 0,
    excludedHosts: "",
    // Links sent by a click (menu, popup) start the app first when it isn't running.
    openApp: true,
    // A "Download video" button beside players on web pages (videobutton.js).
    videoButton: true,
  },

  // Error codes from send(); BR.errorText() turns them into words in the browser's language.
  NOT_RUNNING: "not-running",
  NO_LINKS: "no-links",
  /** Most links "Download all links on this page" sends (the app takes up to 1000 too). */
  MAX_LINKS: 1000,

  /** The browser is asked to keep things still. */
  still() {
    return matchMedia("(prefers-reduced-motion: reduce)").matches;
  },

  /** Changes a sign's words without a snap: `box` eases to its new width and they fade in. */
  swapText(label, text, box = label) {
    if (label.textContent === text) return;
    // A null box: only the words fade, nothing changes size.
    const from = box ? box.offsetWidth : 0;
    label.textContent = text;
    if (BR.still()) return;
    const to = box ? box.offsetWidth : 0;
    if (from && from !== to) box.animate([{ width: `${from}px` }, { width: `${to}px` }], { duration: 220, easing: "ease-out" });
    label.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 220 });
  },

  /** Shows or hides `el`, folding its room open or shut so what's below doesn't jump. */
  fold(el, show) {
    if (el.folding) {
      el.folding.cancel();
      el.folding = null;
    } else if (show !== el.hidden) {
      return;
    }
    el.hidden = false;
    if (BR.still()) {
      el.hidden = !show;
      return;
    }
    const cs = getComputedStyle(el);
    const open = {
      height: `${el.offsetHeight}px`,
      marginTop: cs.marginTop,
      paddingTop: cs.paddingTop,
      paddingBottom: cs.paddingBottom,
      borderTopWidth: cs.borderTopWidth,
      borderBottomWidth: cs.borderBottomWidth,
      opacity: cs.opacity,
      overflow: "hidden",
    };
    const shut = { height: "0px", marginTop: "0px", paddingTop: "0px", paddingBottom: "0px", borderTopWidth: "0px", borderBottomWidth: "0px", opacity: 0, overflow: "hidden" };
    el.folding = el.animate(show ? [shut, open] : [open, shut], { duration: 220, easing: "ease-out", fill: "forwards" });
    el.folding.onfinish = () => {
      el.hidden = !show;
      el.folding.cancel();
      el.folding = null;
    };
  },

  /** Text in the browser's language (_locales/<lang>/messages.json), with $1, $2... filled in. */
  t(key, ...subs) {
    return chrome.i18n.getMessage(key, subs.map(String)) || key;
  },

  /** A send() error for people: known codes translated, anything else (the app's own) as is. */
  errorText(error) {
    if (error === BR.NOT_RUNNING) return BR.t("errNotRunning");
    if (error === BR.NO_LINKS) return BR.t("errNoLinks");
    return error || BR.t("errFailed");
  },

  /**
   * Puts translated text into the page: `data-i18n` sets an element's text, where *bold*,
   * _italic_ and `code` become those elements (built as nodes, never as HTML);
   * `data-i18n-aria` and `data-i18n-title` set those attributes.
   */
  localize(root = document) {
    document.documentElement.lang = BR.t("@@ui_locale").replace("_", "-");
    for (const el of root.querySelectorAll("[data-i18n]")) BR.rich(el, BR.t(el.dataset.i18n));
    for (const el of root.querySelectorAll("[data-i18n-aria]")) el.setAttribute("aria-label", BR.t(el.dataset.i18nAria));
    for (const el of root.querySelectorAll("[data-i18n-title]")) el.title = BR.t(el.dataset.i18nTitle);
  },

  rich(el, text) {
    el.textContent = "";
    const marks = /\*([^*]+)\*|_([^_]+)_|`([^`]+)`/g;
    let last = 0;
    for (let m; (m = marks.exec(text)); ) {
      el.append(text.slice(last, m.index));
      const node = document.createElement(m[1] ? "b" : m[2] ? "i" : "code");
      node.textContent = m[1] || m[2] || m[3];
      el.append(node);
      last = marks.lastIndex;
    }
    el.append(text.slice(last));
  },

  async settings() {
    return chrome.storage.local.get(BR.DEFAULTS);
  },

  base(port) {
    return `http://127.0.0.1:${port}`;
  },

  /** "firefox", "edge" or "chrome" (any other Chromium browser): named in the app's Settings. */
  browserName() {
    const ua = navigator.userAgent;
    return /Firefox\//.test(ua) ? "firefox" : /Edg\//.test(ua) ? "edge" : "chrome";
  },

  /**
   * Resolves to {app, version} when the Downtrail app is reachable, otherwise null. The ping says
   * which browser and extension version asked, so Settings → Integration can list them.
   */
  async ping(port, timeoutMs = 1200) {
    const ctl = new AbortController();
    const timer = setTimeout(() => ctl.abort(), timeoutMs);
    try {
      const who = `ext=${encodeURIComponent(chrome.runtime.getManifest().version)}&browser=${BR.browserName()}`;
      const res = await fetch(`${BR.base(port)}/ping?${who}`, { signal: ctl.signal, cache: "no-store" });
      const json = await res.json();
      // "byterush" is the app id from before the rename; newer apps may answer "downtrail".
      if (!json || (json.app !== "byterush" && json.app !== "downtrail")) return null;
      await BR.keepQueues(json.queues);
      return json;
    } catch {
      return null;
    } finally {
      clearTimeout(timer);
    }
  },

  /**
   * Remembers the app's queues, for "Download later" in the right-click menu. Written only
   * when they change, since a change rebuilds the menu. An app without it sends none.
   */
  async keepQueues(queues) {
    const next = Array.isArray(queues) ? queues : [];
    const { queues: had = [] } = await chrome.storage.local.get("queues");
    if (JSON.stringify(had) !== JSON.stringify(next)) await chrome.storage.local.set({ queues: next });
  },

  /**
   * Cookie header for `url` from the browser's cookie jar. `storeId`: which jar, where the
   * browser keeps several (Firefox's containers).
   */
  async cookieHeader(url, storeId) {
    try {
      // A youtu.be link ends up on youtube.com, which is where the sign-in is.
      const site = BR.hostOf(url) === "youtu.be" ? "https://www.youtube.com/" : url;
      const cookies = await chrome.cookies.getAll(storeId ? { url: site, storeId } : { url: site });
      return cookies.map((c) => `${c.name}=${c.value}`).join("; ");
    } catch {
      return "";
    }
  },

  /**
   * Starts the app through its `downtrail:` link type (registered by the app itself) and waits
   * until it answers. The link carries no data: the links and cookies go over /add as usual.
   * The browser asks once whether to open Downtrail; the helper tab it needs for that is closed
   * again. Resolves to true when the app answers within `waitMs`.
   */
  async openApp(port, waitMs = 15000) {
    let tab = null;
    try {
      tab = await chrome.tabs.create({ url: "downtrail:open", active: true });
    } catch {
      return false;
    }
    let up = false;
    for (const end = Date.now() + waitMs; !up && Date.now() < end; ) {
      await new Promise((r) => setTimeout(r, 500));
      up = !!(await BR.ping(port, 400));
    }
    // Close the helper tab, unless the user has since gone somewhere else in it.
    try {
      const now = await chrome.tabs.get(tab.id);
      if (!now.url || /^(about:blank|downtrail:)/i.test(now.url)) await chrome.tabs.remove(tab.id);
    } catch {}
    return up;
  },

  /**
   * The title of the open tab showing `page`, or "". Browsers often cut a referrer down to the
   * site's address; then the front tab of that site is the one the link was on.
   */
  async pageTitle(page) {
    try {
      const tabs = await chrome.tabs.query({});
      const exact = tabs.find((t) => t.url === page);
      const site = () => tabs.find((t) => t.active && page.endsWith("/") && (t.url || "").startsWith(page));
      return (exact || site() || {}).title || "";
    } catch {
      return "";
    }
  },

  /**
   * Sends links to the app, which opens its "New download" dialog (or, if the user allowed it
   * in the app, starts a single link right away: `started`). `unchecked`: links the dialog
   * lists unticked. Returns {ok: true, accepted, started} or {ok: false, error}.
   */
  async send({ urls, name, referrer, checksum, checksums, unchecked, later, storeId }) {
    const s = await BR.settings();
    const list = [...new Set(urls.filter((u) => BR.isLink(u)))];
    if (!list.length) return { ok: false, error: BR.NO_LINKS };
    const headers = { "user-agent": navigator.userAgent };
    if (referrer && /^https?:/i.test(referrer)) headers.referer = referrer;
    // Cookies only make sense for a single link (they belong to its site).
    if (s.sendCookies && list.length === 1 && /^https?:/i.test(list[0])) {
      const cookie = await BR.cookieHeader(list[0], storeId);
      if (cookie) headers.cookie = cookie;
    }
    const body = { urls: list, headers };
    // "Download later": the id of the queue the link waits in.
    if (later && list.length === 1) body.later = later;
    // The page's title, so the app can find the download by it later.
    const title = headers.referer ? await BR.pageTitle(headers.referer) : "";
    if (title) body.title = title;
    if (name && list.length === 1) body.name = name;
    // A checksum the download page shows for this file (see pageChecksum in background.js).
    if (checksum && list.length === 1) body.checksum = checksum;
    // Several links: each one's checksum from the page, where it could tell which is which.
    if (checksums && list.length > 1) {
      const own = Object.fromEntries(Object.entries(checksums).filter(([u, h]) => list.includes(u) && typeof h === "string"));
      if (Object.keys(own).length) body.checksums = own;
    }
    if (unchecked && list.length > 1) {
      const off = unchecked.filter((u) => list.includes(u));
      if (off.length) body.unchecked = off;
    }
    try {
      const res = await fetch(`${BR.base(s.port)}/add`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(body),
      });
      const json = await res.json().catch(() => ({}));
      return res.ok
        ? { ok: true, accepted: json.accepted ?? list.length, started: json.started === true, queued: json.queued === true }
        : { ok: false, error: json.error || `HTTP ${res.status}` };
    } catch {
      return { ok: false, error: BR.NOT_RUNNING };
    }
  },

  /**
   * Whether a link looks like a file rather than a page: its name has an extension that isn't a
   * web page's (html, php, ...). Used to pick a page's links for the list in the app.
   */
  isFileLink(url) {
    if (!BR.isLink(url)) return false;
    const ext = BR.extOf(url);
    return /^[a-z0-9]{1,5}$/.test(ext) && /[a-z]/.test(ext) && !BR.PAGE_EXTS.has(ext);
  },

  /**
   * A link typed in text, without the sentence's punctuation after it. A closing bracket stays
   * when the link opened it: "setup_(x64).exe". (The app does the same in dropzone.rs.)
   */
  trimLink(link) {
    const opens = { ")": "(", "]": "[", "}": "{" };
    const count = (c) => link.split(c).length - 1;
    for (let c; (c = link.slice(-1)); link = link.slice(0, -1)) {
      if (opens[c] ? count(opens[c]) >= count(c) : !",;'`.!?:".includes(c)) break;
    }
    return link;
  },

  /**
   * For browsers that don't report a clicked download (Ladybird): whether a page or frame
   * response is one, from its headers. It is when the server says "attachment", or sends a type
   * the browser can't show. Returns {filename, size} (size 0: not said), or null.
   */
  responseDownload(headers, url) {
    const get = (name) => ((headers || []).find((h) => h.name.toLowerCase() === name) || {}).value || "";
    const disposition = get("content-disposition");
    const type = get("content-type").split(";")[0].trim().toLowerCase();
    const shown =
      !type ||
      /^(text|image|audio|video|multipart)\//.test(type) ||
      /[+/](xml|json)$/.test(type) ||
      /^application\/(pdf|javascript|ecmascript)$/.test(type);
    if (!/^\s*attachment/i.test(disposition) && shown) return null;

    let filename = "";
    // filename*=UTF-8''... is the exact name; filename="..." the older, plain one.
    const exact = /filename\*\s*=\s*[\w-]*'[\w-]*'([^;]+)/i.exec(disposition);
    if (exact) {
      try {
        filename = decodeURIComponent(exact[1].trim());
      } catch {}
    }
    if (!filename) {
      const plain = /filename\s*=\s*(?:"([^"]*)"|([^;]+))/i.exec(disposition);
      if (plain) filename = (plain[1] ?? plain[2]).trim();
    }
    if (!filename) {
      try {
        filename = decodeURIComponent(new URL(url).pathname.split("/").pop() || "");
      } catch {}
    }
    // Only a file's name, never a path the server made up.
    return { filename: filename.split(/[\\/]/).pop(), size: Number(get("content-length")) || 0 };
  },

  /** An address the app can download: web or FTP. */
  isLink(url) {
    return /^(https?|ftp):\/\//i.test(url || "");
  },

  PAGE_EXTS: new Set("html htm shtml xhtml php php3 php5 asp aspx jsp jspx cgi pl cfm do action".split(" ")),

  extOf(nameOrUrl) {
    let path = nameOrUrl || "";
    try {
      path = new URL(nameOrUrl).pathname;
    } catch {}
    let base = path.split(/[\\/]/).pop() || "";
    try {
      base = decodeURIComponent(base);
    } catch {} // a stray "%" in the name
    const dot = base.lastIndexOf(".");
    return dot > 0 ? base.slice(dot + 1).toLowerCase() : "";
  },

  baseName(path) {
    return (path || "").split(/[\\/]/).pop() || "";
  },

  /** A file name for a video: the link's own if it has one, else the page title. */
  videoName(url, title) {
    let last = url.split(/[?#]/)[0].split("/").pop() || "";
    try {
      last = decodeURIComponent(last).trim();
    } catch {} // a stray "%" in the name
    if (/\.(mp4|m4v|webm|mov|mkv|ogv)$/i.test(last) && last.length > 4) return last;
    const ext = (url.match(/\.(mp4|m4v|webm|mov|mkv|ogv)(?:[?#]|$)/i) || [, "mp4"])[1].toLowerCase();
    const base = (title || "video").replace(/[\\/:*?"<>|]+/g, " ").replace(/\s+/g, " ").trim().slice(0, 80) || "video";
    return `${base}.${ext}`;
  },

  /**
   * Whether a page's own address may be sent for its video. Chromium stores don't allow
   * downloading from YouTube, so the Chrome and Edge builds leave that out (the popup's link
   * field still takes any link).
   */
  pageVideoOk(url) {
    if (!/^https?:/i.test(url || "")) return false;
    return BR.browserName() === "firefox" || !/(^|\.)(youtube\.com|youtu\.be|youtube-nocookie\.com)$/i.test(BR.hostOf(url));
  },

  hostOf(url) {
    try {
      return new URL(url).hostname.toLowerCase();
    } catch {
      return "";
    }
  },

  /**
   * The "never capture" list with `host` added or taken out. Taking out drops every entry
   * that covers the host, a parent domain too.
   */
  setExcluded(list, host, never) {
    const kept = BR.hosts(list).filter((h) => !(host === h || host.endsWith("." + h)));
    if (never) kept.push(host.replace(/^www\./, ""));
    return kept.join(" ");
  },

  /** The sites in a list typed by hand: a pasted address counts as its host. */
  hosts(text) {
    return BR.words(text)
      .map((w) =>
        w
          .replace(/^[a-z][a-z0-9+.-]*:\/\//, "")
          .split(/[/?#]/)[0]
          .replace(/^.*@/, "")
          .replace(/:\d+$/, "")
          .replace(/^\*\./, "")
      )
      // Addresses name "bücher.de" as "xn--bcher-kva.de".
      .map((w) => {
        try {
          return new URL(`http://${w}`).hostname;
        } catch {
          return w;
        }
      })
      .filter(Boolean);
  },

  words(text) {
    return (text || "").toLowerCase().split(/[\s,;]+/).map((w) => w.replace(/^\./, "")).filter(Boolean);
  },

  isExcluded(url, s) {
    const host = BR.hostOf(url);
    return BR.hosts(s.excludedHosts).some((h) => host === h || host.endsWith("." + h));
  },

  /** Should a browser download be handed to Downtrail? */
  shouldCapture(item, s) {
    const url = item.finalUrl || item.url || "";
    if (!/^https?:\/\//i.test(url)) return false; // blob:, data:, file: stay in the browser
    // A private window's downloads mustn't be written down in Downtrail's list.
    if (item.incognito) return false;
    if (BR.isExcluded(url, s) || (item.referrer && BR.isExcluded(item.referrer, s))) return false;
    const size = item.fileSize > 0 ? item.fileSize : item.totalBytes;
    // A small file is quicker left to the browser. An unknown size (0) doesn't count as small.
    if (s.smallerThanMB > 0 && size > 0 && size < s.smallerThanMB * 1024 * 1024) return false;
    const exts = new Set(BR.words(s.extensions));
    const ext = BR.extOf(item.filename) || BR.extOf(url);
    if (ext && exts.has(ext)) return true;
    return s.largerThanMB > 0 && size > 0 && size >= s.largerThanMB * 1024 * 1024;
  },
};

if (typeof self !== "undefined") self.BR = BR;
