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
  el.querySelector(".label").textContent = BR.t(online ? "statusConnected" : "statusNotRunning");
  el.title = online ? BR.t("popStatusOnTitle", info.version || "", port) : BR.t("popStatusOffTitle", `127.0.0.1:${port}`);
  document.body.classList.toggle("is-offline", !online);
  $("version").textContent = online && info.version ? `Downtrail v${info.version}` : "Downtrail";
  $("sendBtn").disabled = !usable();
  $("grab").disabled = !usable();
  for (const b of document.querySelectorAll("#videoList .btn")) b.disabled = !usable();
  $("pageVideoBtn").disabled = !usable();
  $("offlineText").textContent = BR.t(canOpen ? "popOfflineOpen" : "popOfflineStart");
  // The app came up after the popup opened: the page-video button depends on its answer.
  if (videosShown) showVideos();
  watchApp(port);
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

/** Toast text for a sent link: the app either started it or opened its dialog. */
function sentText(res) {
  return BR.t(res.started ? "toastStarted" : "toastSent");
}

/** Toast for a send() result: `okText` when it worked, the error otherwise. */
function sendToast(res, okText) {
  if (res && res.ok) toast(okText);
  else toast(BR.errorText(res && res.error), "err");
}

function setCapture(on) {
  $("capture").setAttribute("aria-checked", String(on));
  // Only meaningful while downloads are being taken.
  $("skipNext").hidden = !on;
}

/** How long "Let the next download stay in the browser" waits for that download. */
const SKIP_MS = 2 * 60 * 1000;

function setSkip(armed) {
  const b = $("skipNext");
  b.setAttribute("aria-pressed", String(armed));
  // Both texts fit one line in every language, so the cards below don't move.
  b.textContent = BR.t(armed ? "popSkipOn" : "popSkipOff");
}

async function init() {
  BR.localize();
  const s = await BR.settings();
  canOpen = s.openApp;
  setCapture(s.capture);
  const { skipUntil = 0 } = await chrome.storage.local.get("skipUntil");
  setSkip(Date.now() < skipUntil);
  [activeTab] = await chrome.tabs.query({ active: true, currentWindow: true });
  setStatus(await BR.ping(s.port), s.port);
  $("link").focus();
  if (activeTab && /^https?:/i.test(activeTab.url || "")) showVideos();
}

/** A file name for a video: the link's own if it has one, else the page title. */
function videoName(url, title) {
  const last = decodeURIComponent((url.split(/[?#]/)[0].split("/").pop() || "").trim());
  if (/\.(mp4|m4v|webm|mov|mkv|ogv)$/i.test(last) && last.length > 4) return last;
  const ext = (url.match(/\.(mp4|m4v|webm|mov|mkv|ogv)(?:[?#]|$)/i) || [, "mp4"])[1].toLowerCase();
  const base = (title || "video").replace(/[\\/:*?"<>|]+/g, " ").replace(/\s+/g, " ").trim().slice(0, 80) || "video";
  return `${base}.${ext}`;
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

/**
 * Whether "Send this page's video" is offered: the app has its video pack on, and the page
 * is http(s). Chromium stores don't allow downloading from YouTube, so the Chrome and Edge
 * builds leave this button off there (the link field still takes any link).
 */
function pageVideoAllowed() {
  if (!videoReady || !activeTab || !/^https?:/i.test(activeTab.url || "")) return false;
  const host = new URL(activeTab.url).hostname;
  return BR.browserName() === "firefox" || !/(^|\.)(youtube\.com|youtu\.be|youtube-nocookie\.com)$/i.test(host);
}

let videosShown = false;

async function showVideos() {
  videosShown = true;
  const found = (await chrome.runtime.sendMessage({ type: "videos", tabId: activeTab.id })) || { videos: [] };
  const list = $("videoList");
  list.textContent = "";
  for (const v of found.videos) {
    const name = videoName(v.url, v.title);
    list.append(videoRow(name, v.url, () => chrome.runtime.sendMessage({ type: "send", urls: [v.url], name, referrer: activeTab.url, tabId: activeTab.id })));
  }
  // Stream playlists go to the app as they are; it downloads their pieces and puts them together.
  for (const v of found.streams || []) {
    const name = (v.title || "").trim().slice(0, 80) || new URL(v.url).hostname;
    list.append(videoRow(name, v.url, () => chrome.runtime.sendMessage({ type: "send", urls: [v.url], referrer: activeTab.url })));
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
  setCapture(on);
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

$("sendForm").addEventListener("submit", async (e) => {
  e.preventDefault();
  const input = $("link");
  const url = input.value.trim();
  if (!/^https?:\/\/\S+$/i.test(url)) {
    shake(input);
    input.focus();
    return;
  }
  const btn = $("sendBtn");
  btn.disabled = true;
  // Through the background page: if the app has to be opened first, this popup closes on the
  // way, and the background finishes the send.
  const res = (await chrome.runtime.sendMessage({ type: "send", urls: [url], referrer: activeTab && activeTab.url })) || {};
  btn.disabled = !usable();
  if (res.ok) {
    btn.classList.add("done");
    input.value = "";
    toast(sentText(res));
    setTimeout(() => btn.classList.remove("done"), 1600);
  } else {
    shake(input);
    toast(BR.errorText(res.error), "err");
  }
});

$("grab").addEventListener("click", async () => {
  if (!activeTab || activeTab.id === undefined) return;
  const btn = $("grab");
  btn.disabled = true;
  $("grabCount").textContent = BR.t("popScanning");
  const found = (await chrome.runtime.sendMessage({ type: "grab", tabId: activeTab.id })) || { urls: [] };
  const n = found.urls.length;
  $("grabCount").textContent = n ? BR.t("popFound", n) : "";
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
