/* Downtrail background: captures browser downloads and adds context-menu actions. */
"use strict";

if (typeof BR === "undefined" && typeof importScripts === "function") {
  importScripts("shared.js"); // Chrome service worker; Firefox loads shared.js via the manifest
}

// URLs we hand back to the browser (app offline or refused) must not be captured again.
const passThrough = new Map();
const PASS_MS = 15000;

function markPassThrough(url) {
  passThrough.set(url, Date.now() + PASS_MS);
}

function isPassThrough(url) {
  const until = passThrough.get(url);
  if (!until) return false;
  if (until < Date.now()) {
    passThrough.delete(url);
    return false;
  }
  return true;
}

// Pages' answers to a form (POST). The app is only given an address, and asking for that
// without the form's data gets something else or nothing, so the browser keeps these.
const fromForm = new Map();

chrome.webRequest.onHeadersReceived.addListener(
  (d) => {
    // A redirect after a form is followed with a plain GET, which forgets the address again.
    if (d.method === "GET") fromForm.delete(d.url);
    else fromForm.set(d.url, Date.now() + PASS_MS);
  },
  { urls: ["http://*/*", "https://*/*"], types: ["main_frame", "sub_frame"] }
);

function isFromForm(url) {
  const until = fromForm.get(url);
  return until !== undefined && until >= Date.now();
}

async function flashBadge(text, color) {
  try {
    await chrome.action.setBadgeBackgroundColor({ color });
    await chrome.action.setBadgeText({ text });
    setTimeout(() => chrome.action.setBadgeText({ text: "" }), 2500);
  } catch {}
}

function notify(title, message) {
  try {
    chrome.notifications.create({
      type: "basic",
      iconUrl: chrome.runtime.getURL("icons/icon-128.png"),
      title,
      message,
    });
  } catch {}
}

/**
 * Sends links to the app. `clicked`: the user asked for this (menu, popup), so if the app isn't
 * running it is started first (setting "Open Downtrail if it isn't running"). Captured downloads
 * never start it: they only reach here when the app already answered.
 */
async function handoff(urls, { name, referrer, tabId, unchecked, clicked, later, storeId } = {}) {
  // Links from a known page: look on that page for the checksum it publishes for each file.
  let checksum = null;
  let checksums = null;
  if (urls.length && tabId !== undefined && tabId >= 0) {
    const found = await pageChecksums(tabId, urls, urls.length === 1 ? name : null).catch(() => ({}));
    if (urls.length === 1) checksum = found[urls[0]] || null;
    else checksums = found;
  }
  // The cookies come from the jar of where the link was (Firefox keeps one per container).
  if (!storeId && tabId !== undefined && tabId >= 0) {
    storeId = await chrome.tabs.get(tabId).then((t) => t.cookieStoreId, () => undefined);
  }
  const job = { urls, name, referrer, checksum, checksums, unchecked, later, storeId };
  let res = await BR.send(job);
  let tried = false;
  if (!res.ok && res.error === BR.NOT_RUNNING && clicked) {
    const s = await BR.settings();
    if (s.openApp) {
      tried = true;
      flashBadge("…", "#2F6590");
      if (await BR.openApp(s.port)) res = await BR.send(job);
    }
  }
  if (res.ok) {
    // The queues may have changed since they were last asked for.
    askQueues();
    flashBadge("✓", "#2F6590");
  } else {
    flashBadge("!", "#B4453D");
    const text = res.error !== BR.NOT_RUNNING ? BR.errorText(res.error) : BR.t(tried ? "notifyDidntOpen" : "notifyStartApp");
    notify("Downtrail", text);
  }
  return res;
}

// Download capture

const handled = new Set();

/** Whether Downtrail should take this download over (rules match and the app is running). */
async function shouldTake(item) {
  if (handled.has(item.id)) return false;
  handled.add(item.id);
  setTimeout(() => handled.delete(item.id), 60000);
  return wanted(item);
}

/** The capture rules for a download, however the browser told of it. */
async function wanted(item) {
  const s = await BR.settings();
  const url = item.finalUrl || item.url;
  if (!s.capture || isPassThrough(url) || isFromForm(url) || !BR.shouldCapture(item, s)) return false;
  // "Let the next download stay in the browser" (popup): this one is it. Used up only by a
  // download that would otherwise have been taken.
  const { skipUntil = 0 } = await chrome.storage.local.get("skipUntil");
  if (Date.now() < skipUntil) {
    await chrome.storage.local.remove("skipUntil");
    return false;
  }
  // Only take over when the app is actually there; otherwise the browser keeps the download.
  return BR.ping(s.port, 900);
}

async function takeOver(item) {
  const url = item.finalUrl || item.url;
  try {
    await chrome.downloads.cancel(item.id);
  } catch {}
  // Firefox can finish a quick download before it is cancelled: the file is already saved.
  const [now] = await chrome.downloads.search({ id: item.id }).catch(() => []);
  if (now && now.state === "complete") return;
  await chrome.downloads.erase({ id: item.id }).catch(() => {});

  const tabId = await tabFor(item.referrer);
  // A GitHub release goes over by its own link, not the short-lived one it redirects to, so
  // the app can watch it for new versions and fetch it again later.
  const release = /^https:\/\/github\.com\/[^/]+\/[^/]+\/releases\/download\//.test(item.url || "");
  const res = await handoff([release ? item.url : url], { name: BR.baseName(item.filename), referrer: item.referrer, tabId, storeId: item.cookieStoreId });
  if (!res.ok) {
    // Give the download back to the browser so nothing is lost.
    markPassThrough(url);
    chrome.downloads.download(item.cookieStoreId ? { url, cookieStoreId: item.cookieStoreId } : { url }).catch(() => {});
  }
}

if (chrome.downloads.onDeterminingFilename) {
  // Chromium: by now the file name, size and type are known, so the rules can be precise.
  // The download waits for the decision (the listener returns true): a download Downtrail
  // takes is cancelled before the browser starts saving it, and `suggest` is only called for
  // one the browser keeps. Calling `suggest` for a download that is no longer in progress
  // (cancelled, failed, or taken over) makes Chromium log "Unchecked runtime.lastError:
  // Download must be in progress", which an extension can't catch.
  chrome.downloads.onDeterminingFilename.addListener((item, suggest) => {
    shouldTake(item)
      .catch(() => false)
      .then(async (take) => {
        if (take) return takeOver(item);
        const [now] = await chrome.downloads.search({ id: item.id }).catch(() => []);
        if (now && now.state === "in_progress") suggest();
      });
    return true;
  });
} else {
  // Firefox
  chrome.downloads.onCreated.addListener(async (item) => {
    if (await shouldTake(item).catch(() => false)) takeOver(item);
  });
}

// Ladybird doesn't report a download started by a page (downloads.onCreated stays silent), so
// there the download is taken from the server's response, before the browser saves it.

/** Where each redirected request began, by request id. */
const redirected = new Map();

async function takeResponse(d) {
  if (d.method !== "GET") return {};
  const started = redirected.get(d.requestId);
  if (d.statusCode >= 300 && d.statusCode < 400) {
    if (!started) {
      redirected.set(d.requestId, d.url);
      setTimeout(() => redirected.delete(d.requestId), 60000);
    }
    return {};
  }
  redirected.delete(d.requestId);
  if (d.statusCode !== 200) return {};
  const file = BR.responseDownload(d.responseHeaders, d.url);
  if (!file) return {};

  let referrer = d.originUrl || d.documentUrl || "";
  if (!referrer && d.tabId >= 0) referrer = await chrome.tabs.get(d.tabId).then((t) => t.url || "", () => "");
  if (referrer === d.url) referrer = "";
  const item = { url: d.url, finalUrl: d.url, filename: file.filename, fileSize: file.size, referrer, incognito: d.incognito };
  if (!(await wanted(item))) return {};

  // As in takeOver: a GitHub release goes over by its own link, not the short-lived one.
  const release = /^https:\/\/github\.com\/[^/]+\/[^/]+\/releases\/download\//.test(started || "");
  const tabId = d.tabId >= 0 ? d.tabId : undefined;
  // Not awaited: the response is stopped now, whatever the app takes to answer.
  handoff([release ? started : d.url], { name: file.filename, referrer, tabId, storeId: d.cookieStoreId }).then((res) => {
    if (res.ok) return;
    // Give the download back to the browser so nothing is lost.
    markPassThrough(d.url);
    chrome.downloads.download({ url: d.url }).catch(() => {});
  });
  return { cancel: true };
}

if (/Ladybird\//.test(navigator.userAgent)) {
  try {
    chrome.webRequest.onHeadersReceived.addListener(
      (d) => takeResponse(d).catch(() => ({})),
      { urls: ["http://*/*", "https://*/*"], types: ["main_frame", "sub_frame"] },
      ["blocking", "responseHeaders"]
    );
  } catch (e) {
    // A package without "webRequestBlocking": downloads stay in the browser.
    console.warn("Downtrail can't capture downloads here:", e.message);
  }
}

// Context menus

// onInstalled and onStartup can both fire in one start (Helium and some other Chromium builds
// do), and two overlapping rebuilds would each clear the menu and then both create the items:
// "duplicate id" errors. Rebuilds are queued one after another, and any leftover duplicate is
// ignored rather than reported as an unchecked error.
let menusQueue = Promise.resolve();
const MENUS = [
  { id: "br-link", title: "menuLink", contexts: ["link"] },
  { id: "br-media", title: "menuMedia", contexts: ["image", "video", "audio"] },
  { id: "br-all", title: "menuAll", contexts: ["page"] },
  { id: "br-selection", title: "menuSelection", contexts: ["selection"] },
];

/** "Download later", on links: one entry, or one per queue under it when there are several. */
function laterMenus(queues) {
  if (!queues.length) return [];
  const top = { id: `br-later-${queues.length === 1 ? queues[0].id : "top"}`, title: BR.t("menuLater"), contexts: ["link"] };
  if (queues.length === 1) return [top];
  // A "&" in a queue's name would be read as an access key.
  return [top, ...queues.map((q) => ({ id: `br-later-${q.id}`, parentId: top.id, title: q.name.replace(/&/g, "&&"), contexts: ["link"] }))];
}

function createMenus() {
  menusQueue = menusQueue.then(async () => {
    const { queues = [] } = await chrome.storage.local.get("queues");
    const menus = MENUS.map((m) => ({ ...m, title: BR.t(m.title) }));
    menus.splice(1, 0, ...laterMenus(queues));
    return new Promise((resolve) => {
      chrome.contextMenus.removeAll(() => {
        void chrome.runtime.lastError;
        let left = menus.length;
        for (const m of menus) {
          chrome.contextMenus.create(m, () => {
            void chrome.runtime.lastError;
            if (--left === 0) resolve();
          });
        }
      });
    });
  });
}

chrome.storage.onChanged.addListener((changes, area) => {
  if (area === "local" && changes.queues) createMenus();
});

/** A ping notes the app's queues, which the "Download later" menu is built from. */
function askQueues() {
  BR.settings().then((s) => BR.ping(s.port));
}

chrome.runtime.onInstalled.addListener(createMenus);
chrome.runtime.onInstalled.addListener(askQueues);
if (chrome.runtime.onStartup) {
  chrome.runtime.onStartup.addListener(createMenus);
  chrome.runtime.onStartup.addListener(askQueues);
}

/**
 * A picture or player whose address only works inside its page. A video or sound goes as the
 * page, for the app's video pack; otherwise the user is told why nothing was sent.
 */
async function sendInPage(info, tab) {
  if (info.mediaType === "image") {
    notify("Downtrail", BR.t("notifyInPage"));
    return;
  }
  const res = await sendVideo({ src: "", pageUrl: info.frameUrl || info.pageUrl, title: tab && tab.title }, tab);
  if (!res.ok) notify("Downtrail", res.message);
}

/** Sends every file link on the page to the app's list (menu and keyboard). */
async function sendPageLinks(tab, referrer) {
  const { urls, unchecked } = await grabLinks(tab.id);
  if (!urls.length) {
    notify("Downtrail", BR.t("notifyNoLinks"));
    return;
  }
  handoff(urls, { referrer, tabId: tab.id, unchecked, clicked: true });
}

// Keyboard shortcuts (manifest "commands")

chrome.commands.onCommand.addListener(async (command, tab) => {
  if (command === "toggle-capture") {
    const on = !(await BR.settings()).capture;
    await chrome.storage.local.set({ capture: on });
    // The keys work with no window of ours open, so the change is said out loud.
    notify("Downtrail", BR.t(on ? "toastCaptureOn" : "toastCaptureOff"));
    return;
  }
  if (command !== "send-page") return;
  if (!tab) [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
  if (tab && tab.id !== undefined) sendPageLinks(tab, tab.url);
});

chrome.contextMenus.onClicked.addListener(async (info, tab) => {
  const referrer = info.pageUrl || (tab && tab.url);
  const later = /^br-later-(\d+)$/.exec(info.menuItemId);
  if (later && info.linkUrl) {
    handoff([info.linkUrl], { referrer, tabId: tab && tab.id, storeId: tab && tab.cookieStoreId, clicked: true, later: Number(later[1]) });
  } else if (info.menuItemId === "br-link" && info.linkUrl) {
    handoff([info.linkUrl], { referrer, tabId: tab && tab.id, clicked: true });
  } else if (info.menuItemId === "br-media" && info.srcUrl) {
    if (/^(blob|data):/i.test(info.srcUrl)) sendInPage(info, tab);
    else handoff([info.srcUrl], { referrer, storeId: tab && tab.cookieStoreId, clicked: true });
  } else if (info.menuItemId === "br-all" && tab && tab.id !== undefined) {
    sendPageLinks(tab, referrer);
  } else if (info.menuItemId === "br-selection" && tab && tab.id !== undefined) {
    const { urls, unchecked } = await selectionLinks(tab.id);
    if (!urls.length) {
      notify("Downtrail", BR.t("notifyNoLinksSelection"));
      return;
    }
    handoff(urls, { referrer, tabId: tab.id, unchecked, clicked: true });
  }
});

// Checksums shown on the download page

/** The tab showing `pageUrl` (a captured download's referrer), if one is open. */
async function tabFor(pageUrl) {
  if (!pageUrl) return undefined;
  try {
    const tabs = await chrome.tabs.query({});
    const exact = tabs.filter((t) => t.url === pageUrl);
    const t = exact.find((t) => t.active) || exact[0];
    return t ? t.id : undefined;
  } catch {
    return undefined;
  }
}

/**
 * Looks on the page in `tabId` for checksums that clearly belong to the files at `linkUrls`
 * (`fileName`: the name of a single link's file, if known). For each link: one next to the link
 * itself (in its table row, list item or a small block around it), or on a line that names the
 * file. Several different hashes there means it can't tell which one is this file's, so that
 * link gets none; so does a hash found for two different links. Only the hashes come back
 * ({link: hash}); the page's text stays in the page.
 */
async function pageChecksums(tabId, linkUrls, fileName) {
  const run = chrome.scripting.executeScript({
    target: { tabId },
    args: [linkUrls.slice(0, 500), fileName || ""],
    func: (linkUrls, fileName) => {
      const pageText = document.body.innerText || "";
      const pageLines = pageText.split("\n");
      const anchorsAll = [...document.querySelectorAll("a[href]")];
      const one = (linkUrl, fileName) => {
      const HEX = /\b(?:[0-9a-f]{128}|[0-9a-f]{64}|[0-9a-f]{40}|[0-9a-f]{32})\b/gi;
      const strip = (u) => u.split(/[?#]/)[0];
      const lastPart = (u) => {
        try {
          return decodeURIComponent(strip(u).split("/").pop() || "");
        } catch {
          return "";
        }
      };
      const name = fileName || lastPart(linkUrl);
      const hashes = (text) => [...new Set((text.match(HEX) || []).map((h) => h.toLowerCase()))];
      // The strongest kind of hash found, if there is exactly one of it; null if none; false
      // if several (ambiguous).
      const pick = (list) => {
        for (const len of [128, 64, 40, 32]) {
          const of = list.filter((h) => h.length === len);
          if (of.length === 1) return of[0];
          if (of.length > 1) return false;
        }
        return null;
      };
      // 1. Next to the link.
      const lower = name.toLowerCase();
      const anchors = anchorsAll.filter((a) => {
        const href = strip(a.href);
        return href === strip(linkUrl) || (lower && lastPart(href).toLowerCase() === lower);
      });
      for (const a of anchors) {
        let el = a;
        for (let depth = 0; depth < 5 && el && el !== document.body; depth++) {
          const text = el.innerText || "";
          if (text.length > 4000) break;
          const found = pick(hashes(text));
          if (found) return found;
          if (found === false) break;
          el = el.parentElement;
        }
      }
      // 2. A line naming the file (a checksum listing, or a table row's text).
      if (lower) {
        const esc = lower.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
        const named = new RegExp("(^|[^\\w.-])" + esc + "($|[^\\w.-])", "i");
        const lines = pageLines.filter((l) => named.test(l));
        const found = pick([...new Set(lines.flatMap(hashes))]);
        if (found) return found;
      }
      return null;
      };
      const out = {};
      const owners = {};
      for (const u of linkUrls) {
        const h = one(u, linkUrls.length === 1 ? fileName : "");
        if (!h) continue;
        out[u] = h;
        (owners[h] = owners[h] || []).push(u);
      }
      // One hash next to two different files belongs to neither for sure.
      for (const [h, us] of Object.entries(owners)) {
        if (us.length > 1) us.forEach((u) => delete out[u]);
      }
      return out;
    },
  });
  const timeout = new Promise((resolve) => setTimeout(() => resolve(null), linkUrls.length > 1 ? 4000 : 1500));
  const result = await Promise.race([run, timeout]);
  const found = Array.isArray(result) && result[0] ? result[0].result : null;
  return found && typeof found === "object" ? found : {};
}

// Videos the page plays (popup)

/**
 * The video files the page in `tabId` plays or has loaded, in every frame: <video> and
 * <source> addresses, and media files in the page's resource list. Stream playlists
 * (.m3u8/.mpd) are listed apart, for the app to download in pieces. A blob: player has no
 * address to hand over, so it only sets `streamed` (the app can try the page itself).
 * Returns {videos: [{url, title}], streams: [{url, title}], streamed}.
 */
async function pageVideos(tabId) {
  let results = [];
  try {
    results = await chrome.scripting.executeScript({
      target: { tabId, allFrames: true },
      func: () => {
        const FILE = /\.(mp4|m4v|webm|mov|mkv|ogv)(?:[?#]|$)/i;
        const STREAM = /\.(m3u8|mpd)(?:[?#]|$)/i;
        const found = new Set();
        const lists = new Set();
        let streamed = false;
        const add = (u) => {
          if (!u) return;
          if (u.startsWith("blob:")) {
            streamed = true;
            return;
          }
          if (!/^https?:\/\//i.test(u)) return;
          if (STREAM.test(u)) lists.add(u.split("#")[0]);
          else found.add(u.split("#")[0]);
        };
        document.querySelectorAll("video").forEach((v) => {
          add(v.currentSrc || v.src);
          v.querySelectorAll("source[src]").forEach((s) => add(s.src));
        });
        for (const e of performance.getEntriesByType("resource")) {
          if (FILE.test(e.name) || STREAM.test(e.name)) add(e.name);
        }
        // Each frame's own address: its hosts check that the request came from there.
        const page = /^https?:/i.test(location.href) ? location.href : "";
        return { videos: [...found], lists: [...lists], streamed, title: document.title || "", page };
      },
    });
  } catch {
    return { videos: [], streams: [], streamed: false };
  }
  const videos = new Map();
  const streams = new Map();
  let streamed = false;
  for (const r of results || []) {
    const v = r && r.result;
    if (!v) continue;
    streamed = streamed || v.streamed;
    for (const url of v.videos) if (!videos.has(url)) videos.set(url, v);
    for (const url of v.lists) if (!streams.has(url)) streams.set(url, v);
  }
  const top = (m) => [...m].slice(0, 20).map(([url, v]) => ({ url, title: v.title, page: v.page }));
  return { videos: top(videos), streams: top(streams), streamed };
}

// Page link collection (used by the context menu and the popup)

/**
 * Every file link on the page, for the list in the app's New download dialog: links of the
 * capture list's types come first and ticked; other files (`unchecked`) are listed unticked, so
 * nothing useful is left out unseen. At most BR.MAX_LINKS. Returns {urls, unchecked, more}
 * (`more`: links left out over the limit).
 */
async function grabLinks(tabId) {
  const s = await BR.settings();
  let found = [];
  try {
    const [result] = await chrome.scripting.executeScript({
      target: { tabId },
      func: () => {
        const out = new Set();
        document.querySelectorAll("a[href]").forEach((a) => out.add(a.href));
        document.querySelectorAll("video[src], audio[src], source[src]").forEach((m) => out.add(m.src));
        return [...out];
      },
    });
    found = (result && result.result) || [];
  } catch {
    return { urls: [], unchecked: [], more: 0 };
  }
  const exts = new Set(BR.words(s.extensions));
  const files = [...new Set(found.map((u) => u.split("#")[0]))].filter((u) => BR.isFileLink(u));
  const listed = files.filter((u) => exts.has(BR.extOf(u)));
  const others = files.filter((u) => !exts.has(BR.extOf(u)));
  const urls = [...listed, ...others].slice(0, BR.MAX_LINKS);
  const unchecked = others.filter((u) => urls.includes(u));
  return { urls, unchecked, more: files.length - urls.length };
}

/**
 * The links inside the text the user selected on the page: link elements (also ones only partly
 * in the selection) and plain-text addresses. Links to files are ticked in the list; any other
 * link is in it too, unticked, because the user chose that text on purpose.
 */
async function selectionLinks(tabId) {
  let found = [];
  try {
    const results = await chrome.scripting.executeScript({
      target: { tabId, allFrames: true },
      func: () => {
        const sel = window.getSelection();
        const out = new Set();
        if (!sel || sel.rangeCount === 0 || sel.isCollapsed) return { links: [], typed: [] };
        for (let i = 0; i < sel.rangeCount; i++) {
          const part = sel.getRangeAt(i).cloneContents();
          part.querySelectorAll("a[href]").forEach((a) => {
            try {
              out.add(new URL(a.getAttribute("href"), document.baseURI).href);
            } catch {}
          });
          part.querySelectorAll("video[src], audio[src], source[src]").forEach((m) => {
            try {
              out.add(new URL(m.getAttribute("src"), document.baseURI).href);
            } catch {}
          });
        }
        // Addresses written out as text still carry the punctuation around them.
        return { links: [...out], typed: sel.toString().match(/(?:https?|ftp):\/\/[^\s<>"]+/g) || [] };
      },
    });
    found = results.flatMap((r) => (r && r.result ? [...r.result.links, ...r.result.typed.map(BR.trimLink)] : []));
  } catch {
    return { urls: [], unchecked: [], more: 0 };
  }
  const all = [...new Set(found.map((u) => u.split("#")[0]).filter((u) => BR.isLink(u)))];
  const files = all.filter((u) => BR.isFileLink(u));
  const others = all.filter((u) => !BR.isFileLink(u));
  const urls = [...files, ...others].slice(0, BR.MAX_LINKS);
  const unchecked = others.filter((u) => urls.includes(u));
  return { urls, unchecked, more: all.length - urls.length };
}

// The button beside a page's video players (videobutton.js)

/**
 * Sends what a player plays: its file if it has one, else the page (the app's video pack lists
 * the qualities), else the stream playlist the page loaded. `message`: why it didn't go.
 */
async function sendVideo(msg, tab) {
  const pageUrl = msg.pageUrl;
  const tabId = tab && tab.id;
  let urls = [];
  let name;
  if (msg.src) {
    urls = [msg.src];
    name = BR.videoName(msg.src, msg.title);
  } else {
    const s = await BR.settings();
    let info = await BR.ping(s.port);
    if (!info && s.openApp && (await BR.openApp(s.port))) info = await BR.ping(s.port);
    if (!info) return { ok: false, message: BR.t("errNotRunning") };
    if (info.video && BR.pageVideoOk(pageUrl)) urls = [pageUrl];
    else if (msg.streams && msg.streams.length) urls = [msg.streams[0]];
    else return { ok: false, message: BR.t("vidNeedPack") };
  }
  const res = await handoff(urls, { name, referrer: pageUrl, tabId, clicked: true });
  return res.ok ? res : { ok: false, message: BR.errorText(res.error) };
}

chrome.runtime.onMessage.addListener((msg, sender, reply) => {
  if (msg && msg.type === "videoCan") {
    BR.settings()
      .then((s) => BR.ping(s.port))
      .then((info) => reply({ video: !!(info && info.video) }));
    return true;
  }
  if (msg && msg.type === "videoFrame") {
    // A frame that is all player: the page around it has room for the button.
    if (sender.tab) chrome.tabs.sendMessage(sender.tab.id, { type: "videoFrame", frameUrl: sender.url, info: msg.info }, { frameId: 0 }).catch(() => {});
    return false;
  }
  if (msg && msg.type === "videoSend") {
    sendVideo(msg, sender.tab).then(reply);
    return true;
  }
  if (msg && msg.type === "grab") {
    grabLinks(msg.tabId).then(reply);
    return true; // async reply
  }
  if (msg && msg.type === "videos") {
    pageVideos(msg.tabId).then(reply);
    return true;
  }
  if (msg && msg.type === "send") {
    // From the popup: the tab it was opened on says which cookie jar.
    chrome.tabs
      .query({ active: true, currentWindow: true })
      .then(([tab]) => tab && tab.cookieStoreId, () => undefined)
      .then((storeId) => handoff(msg.urls, { name: msg.name, referrer: msg.referrer, tabId: msg.tabId, storeId, unchecked: msg.unchecked, later: msg.later, clicked: true }))
      .then(reply);
    return true;
  }
  if (msg && msg.type === "openApp") {
    BR.settings()
      .then((s) => BR.openApp(s.port))
      .then(reply);
    return true;
  }
  return false;
});
