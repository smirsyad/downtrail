"use strict";

const $ = (id) => document.getElementById(id);
let online = false;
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
  const el = $("status");
  el.className = `status ${online ? "online" : "offline"}`;
  el.querySelector(".label").textContent = online ? "Connected" : "Not running";
  el.title = online ? `Downtrail ${info.version || ""} on port ${port}` : `Nothing answered on 127.0.0.1:${port}`;
  document.body.classList.toggle("is-offline", !online);
  $("version").textContent = online && info.version ? `Downtrail v${info.version}` : "Downtrail";
  $("sendBtn").disabled = !usable();
  $("grab").disabled = !usable();
  $("offlineText").textContent = canOpen
    ? "The Downtrail app isn't running. Sending a link opens it. Until then, the browser keeps handling downloads itself."
    : "The Downtrail app isn't running. Start it on this computer to send downloads. Until then, the browser keeps handling downloads itself.";
}

/** Whether the send buttons can do anything: the app is running, or can be opened. */
function usable() {
  return online || canOpen;
}

/** Toast text for a sent link: the app either started it or opened its dialog. */
function sentText(res) {
  return res.started ? "Started in Downtrail" : "Sent. Confirm it in Downtrail";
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
  // Both the same length, so the button keeps one line and the cards below don't move.
  b.textContent = armed ? "Next download stays in the browser · Undo" : "Let the next download stay in the browser";
}

async function init() {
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

async function showVideos() {
  const found = (await chrome.runtime.sendMessage({ type: "videos", tabId: activeTab.id })) || { videos: [] };
  const list = $("videoList");
  list.textContent = "";
  for (const v of found.videos) {
    const name = videoName(v.url, v.title);
    const row = document.createElement("div");
    row.className = "video";
    const label = document.createElement("span");
    label.className = "name";
    label.textContent = name;
    label.title = v.url;
    const btn = document.createElement("button");
    btn.className = "btn";
    btn.textContent = "Download";
    btn.setAttribute("aria-label", `Download ${name}`);
    btn.disabled = !usable();
    btn.addEventListener("click", async () => {
      btn.disabled = true;
      const res = await chrome.runtime.sendMessage({ type: "send", urls: [v.url], name, referrer: activeTab.url, tabId: activeTab.id });
      btn.disabled = !usable();
      toast(res && res.ok ? sentText(res) : (res && res.error) || "Failed", res && res.ok ? "ok" : "err");
    });
    row.append(label, btn);
    list.append(row);
  }
  $("streamed").hidden = !found.streamed;
  $("videos").classList.toggle("has", found.videos.length > 0 || !!found.streamed);
}

$("capture").addEventListener("click", async () => {
  const on = $("capture").getAttribute("aria-checked") !== "true";
  setCapture(on);
  await chrome.storage.local.set({ capture: on });
  toast(on ? "Downloads will go to Downtrail" : "Browser keeps its downloads");
});

$("skipNext").addEventListener("click", async () => {
  const armed = $("skipNext").getAttribute("aria-pressed") !== "true";
  if (armed) {
    await chrome.storage.local.set({ skipUntil: Date.now() + SKIP_MS });
  } else {
    await chrome.storage.local.remove("skipUntil");
  }
  setSkip(armed);
  toast(armed ? "Start the download within 2 minutes" : "Downloads will go to Downtrail");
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
    toast(res.error || "Failed", "err");
  }
});

$("grab").addEventListener("click", async () => {
  if (!activeTab || activeTab.id === undefined) return;
  const btn = $("grab");
  btn.disabled = true;
  $("grabCount").textContent = "Scanning…";
  const found = (await chrome.runtime.sendMessage({ type: "grab", tabId: activeTab.id })) || { urls: [] };
  const n = found.urls.length;
  $("grabCount").textContent = n ? `${n} found` : "";
  if (!n) {
    shake(btn);
    toast("No downloadable links on this page", "err");
    btn.disabled = !usable();
    return;
  }
  const res = await chrome.runtime.sendMessage({ type: "send", urls: found.urls, unchecked: found.unchecked, referrer: activeTab.url, tabId: activeTab.id });
  btn.disabled = !usable();
  const sent = found.more ? `Sent the first ${n} links to Downtrail` : `Sent ${n} link${n > 1 ? "s" : ""} to Downtrail`;
  toast(res && res.ok ? sent : (res && res.error) || "Failed", res && res.ok ? "ok" : "err");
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
    toast("Downtrail didn't open. Start it from the Start menu.", "err");
  }
});

$("openOptions").addEventListener("click", () => chrome.runtime.openOptionsPage());

init();
