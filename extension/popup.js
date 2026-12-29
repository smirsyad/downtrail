"use strict";

const $ = (id) => document.getElementById(id);
let online = false;
// The app answered its ping with "video": its video pack is on and ready.
let videoReady = false;
// Sending while the app is closed starts it first ("Open Downtrail if it isn't running").
let canOpen = true;
let activeTab = null;
let toastTimer = 0;

function toast(text, kind = "ok") {
  const el = $("toast");
  el.textContent = text;
  el.className = `toast ${kind}`;
  void el.offsetWidth; // restart the transition
  el.classList.add("show");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => el.classList.remove("show"), 2400);
}

function shake(el) {
  el.classList.remove("shake");
  void el.offsetWidth;
  el.classList.add("shake");
}

function setStatus(info, port) {
  online = !!info;
  videoReady = !!(info && info.video);
  const el = $("status");
  el.className = `status ${online ? "online" : "offline"}`;
  BR.swapText(el.querySelector(".label"), BR.t(online ? "statusConnected" : "statusNotRunning"), el);
  el.title = online ? BR.t("popStatusOnTitle", info.version || "", port) : BR.t("popStatusOffTitle", `127.0.0.1:${port}`);
  document.body.classList.toggle("is-offline", !online);
  const app = online && info.version ? `Downtrail v${info.version}` : "Downtrail";
  $("version").textContent = `${app} · ${BR.t("popExtVersion", chrome.runtime.getManifest().version)}`;
  showLater((info && info.queues) || []);
  $("sendBtn").disabled = !usable();
  $("grab").disabled = !usable();
  for (const b of document.querySelectorAll("#videoList .btn")) b.disabled = !usable();
  $("pageVideoBtn").disabled = !usable();
  $("offlineText").textContent = BR.t(canOpen ? "popOfflineOpen" : "popOfflineStart");
  // The app came up after the popup opened: the page-video button depends on its answer.
  if (videosShown) showVideos();
  watchApp(port);
}

/** "Download later" under "Send a link", with a queue to pick when there is more than one. */
function showLater(queues) {
  const pick = $("laterQueue");
  const chosen = pick.value;
  pick.textContent = "";
  for (const q of queues) pick.add(new Option(q.name, q.id));
  if (queues.some((q) => String(q.id) === chosen)) pick.value = chosen;
  pick.hidden = queues.length < 2;
  $("laterRow").hidden = !queues.length;
}

/** While the app isn't running, check again every 2 seconds so the popup turns live when it starts. */
let recheck = 0;
function watchApp(port) {
  clearTimeout(recheck);
  if (online) return;
  recheck = setTimeout(async () => {
    const info = await BR.ping(port);
    if (info) setStatus(info, port);
    else watchApp(port);
  }, 2000);
}

/** Whether the send buttons can do anything: the app is running, or can be opened. */
function usable() {
  return online || canOpen;
}

/** Toast text for a sent link: the app started it, queued it, or opened its dialog. */
function sentText(res) {
  return BR.t(res.queued ? "toastQueued" : res.started ? "toastStarted" : "toastSent");
}

/** Toast for a send() result: `okText` when it worked, the error otherwise. */
function sendToast(res, okText) {
  if (res && res.ok) toast(okText);
  else toast(BR.errorText(res && res.error), "err");
}

function setCapture(on, animate) {
  $("capture").setAttribute("aria-checked", String(on));
  showSite(on, animate);
  // Only meaningful while downloads are being taken. Folds when switched, not when the popup opens.
  if (animate) BR.fold($("skipNext"), on);
  else $("skipNext").hidden = !on;
}

// The open tab's host, when the tab is a web page.
let siteHost = "";

/** "Never capture on this site", while captures are on and the tab is a web page. */
function showSite(on, animate) {
  const show = on && !!siteHost;
  if (animate) BR.fold($("siteRow"), show);
  else $("siteRow").hidden = !show;
}

/** How long "Let the next download stay in the browser" waits for that download. */
const SKIP_MS = 2 * 60 * 1000;

function setSkip(armed) {
  const b = $("skipNext");
  b.setAttribute("aria-pressed", String(armed));
  // Both texts fit one line in every language, so the cards below don't move.
  const text = BR.t(armed ? "popSkipOn" : "popSkipOff");
  // The words sit in their own element, so they can fade without the button's border.
  const words = b.firstElementChild;
  if (words) BR.swapText(words, text, null);
  else b.appendChild(document.createElement("span")).textContent = text;
}

async function init() {
  BR.localize();
  const s = await BR.settings();
  canOpen = s.openApp;
  [activeTab] = await chrome.tabs.query({ active: true, currentWindow: true });
  siteHost = activeTab && /^https?:/i.test(activeTab.url || "") ? BR.hostOf(activeTab.url) : "";
  if (siteHost) $("neverHere").setAttribute("aria-checked", String(BR.isExcluded(activeTab.url, s)));
  setCapture(s.capture);
  const { skipUntil = 0 } = await chrome.storage.local.get("skipUntil");
  setSkip(Date.now() < skipUntil);
  setStatus(await BR.ping(s.port), s.port);
  $("link").focus();
  if (activeTab && /^https?:/i.test(activeTab.url || "")) showVideos();
}

/** One row of the video list: a name and its Download button; `send` hands the link over. */
function videoRow(name, title, send) {
  const row = document.createElement("div");
  row.className = "video";
  const label = document.createElement("span");
  label.className = "name";
  label.textContent = name;
  label.title = title;
  const btn = document.createElement("button");
  btn.className = "btn";
  btn.textContent = BR.t("popDownload");
  btn.setAttribute("aria-label", BR.t("popDownloadAria", name));
  btn.disabled = !usable();
  btn.addEventListener("click", async () => {
    btn.disabled = true;
    const res = await send();
    btn.disabled = !usable();
    sendToast(res, res && sentText(res));
  });
  row.append(label, btn);
  return row;
}

/** Whether "Send this page's video" is offered: the app has its video pack on, and the page may be sent. */
function pageVideoAllowed() {
  return videoReady && !!activeTab && BR.pageVideoOk(activeTab.url);
}

let videosShown = false;

async function showVideos() {
  videosShown = true;
  const found = (await chrome.runtime.sendMessage({ type: "videos", tabId: activeTab.id })) || { videos: [] };
  const list = $("videoList");
  list.textContent = "";
  for (const v of found.videos) {
    const name = BR.videoName(v.url, v.title);
    list.append(videoRow(name, v.url, () => chrome.runtime.sendMessage({ type: "send", urls: [v.url], name, referrer: v.page || activeTab.url, tabId: activeTab.id })));
  }
  // Stream playlists go to the app as they are; it downloads their pieces and puts them together.
  for (const v of found.streams || []) {
    const name = (v.title || "").trim().slice(0, 80) || new URL(v.url).hostname;
    list.append(videoRow(name, v.url, () => chrome.runtime.sendMessage({ type: "send", urls: [v.url], referrer: v.page || activeTab.url })));
  }
  const anyVideo = found.videos.length > 0 || (found.streams || []).length > 0 || !!found.streamed;
  const page = anyVideo && pageVideoAllowed();
  $("pageVideoBtn").hidden = !page;
  // A player with no address of its own needs the app's video pack, so say so when it isn't on.
  $("streamed").hidden = !found.streamed || page || (found.streams || []).length > 0;
  $("videos").classList.toggle("has", anyVideo);
}

$("pageVideoBtn").addEventListener("click", async () => {
  const btn = $("pageVideoBtn");
  btn.disabled = true;
  // The page's own address: the app looks the video up there and lists the qualities.
  const res = await chrome.runtime.sendMessage({ type: "send", urls: [activeTab.url], referrer: activeTab.url });
  btn.disabled = !usable();
  sendToast(res, res && sentText(res));
});

$("capture").addEventListener("click", async () => {
  const on = $("capture").getAttribute("aria-checked") !== "true";
  setCapture(on, true);
  await chrome.storage.local.set({ capture: on });
  toast(BR.t(on ? "toastCaptureOn" : "toastCaptureOff"));
});

$("skipNext").addEventListener("click", async () => {
  const armed = $("skipNext").getAttribute("aria-pressed") !== "true";
  if (armed) {
    await chrome.storage.local.set({ skipUntil: Date.now() + SKIP_MS });
  } else {
    await chrome.storage.local.remove("skipUntil");
  }
  setSkip(armed);
  toast(BR.t(armed ? "toastSkipArmed" : "toastCaptureOn"));
});

$("neverHere").addEventListener("click", async () => {
  const never = $("neverHere").getAttribute("aria-checked") !== "true";
  $("neverHere").setAttribute("aria-checked", String(never));
  const s = await BR.settings();
  await chrome.storage.local.set({ excludedHosts: BR.setExcluded(s.excludedHosts, siteHost, never) });
  toast(BR.t(never ? "toastSiteOff" : "toastSiteOn", siteHost));
});

/** Sends the typed link: now, or (`later`) to wait in that queue. */
async function sendTyped(later) {
  const input = $("link");
  const url = input.value.trim();
  if (!BR.isLink(url) || /\s/.test(url)) {
    shake(input);
    input.focus();
    return;
  }
  const btn = later ? $("laterBtn") : $("sendBtn");
  btn.disabled = true;
  // Through the background page: if the app has to be opened first, this popup closes on the
  // way, and the background finishes the send.
  const res = (await chrome.runtime.sendMessage({ type: "send", urls: [url], referrer: activeTab && activeTab.url, later })) || {};
  btn.disabled = !usable();
  if (res.ok) {
    if (!later) btn.classList.add("done");
    input.value = "";
    toast(sentText(res));
    setTimeout(() => btn.classList.remove("done"), 1600);
  } else {
    shake(input);
    toast(BR.errorText(res.error), "err");
  }
}

$("sendForm").addEventListener("submit", (e) => {
  e.preventDefault();
  sendTyped();
});

$("laterBtn").addEventListener("click", () => sendTyped(Number($("laterQueue").value)));

$("grab").addEventListener("click", async () => {
  if (!activeTab || activeTab.id === undefined) return;
  const btn = $("grab");
  btn.disabled = true;
  BR.swapText($("grabCount"), BR.t("popScanning"), null);
  const found = (await chrome.runtime.sendMessage({ type: "grab", tabId: activeTab.id })) || { urls: [] };
  const n = found.urls.length;
  BR.swapText($("grabCount"), n ? BR.t("popFound", n) : "", null);
  if (!n) {
    shake(btn);
    toast(BR.t("errNoLinks"), "err");
    btn.disabled = !usable();
    return;
  }
  const res = await chrome.runtime.sendMessage({ type: "send", urls: found.urls, unchecked: found.unchecked, referrer: activeTab.url, tabId: activeTab.id });
  btn.disabled = !usable();
  sendToast(res, found.more ? BR.t("toastSentFirst", n) : n === 1 ? BR.t("toastSentOne") : BR.t("toastSentMany", n));
});

$("openApp").addEventListener("click", async () => {
  $("openApp").disabled = true;
  // The popup usually closes while the browser asks to open the app; if it stays, show the result.
  const up = await chrome.runtime.sendMessage({ type: "openApp" });
  $("openApp").disabled = false;
  if (up) {
    const s = await BR.settings();
    setStatus(await BR.ping(s.port), s.port);
  } else {
    toast(BR.t("toastDidntOpen"), "err");
  }
});

$("openOptions").addEventListener("click", () => chrome.runtime.openOptionsPage());

init();
