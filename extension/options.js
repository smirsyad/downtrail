"use strict";

const $ = (id) => document.getElementById(id);
let savedTimer = 0;
let toastTimer = 0;

function toast(text, kind = "ok") {
  const el = $("toast");
  el.textContent = text;
  el.className = `toast ${kind}`;
  void el.offsetWidth;
  el.classList.add("show");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => el.classList.remove("show"), 2600);
}

function flashSaved() {
  $("saved").classList.add("show");
  clearTimeout(savedTimer);
  savedTimer = setTimeout(() => $("saved").classList.remove("show"), 1400);
}

async function refreshStatus() {
  const s = await BR.settings();
  const el = $("status");
  el.className = "status pending";
  BR.swapText(el.querySelector(".label"), BR.t("statusChecking"), el);
  const info = await BR.ping(s.port);
  el.className = `status ${info ? "online" : "offline"}`;
  BR.swapText(el.querySelector(".label"), info ? BR.t("optConnectedVersion", info.version || "?") : BR.t("optAppNotRunning"), el);
  return info;
}

async function save(patch) {
  await chrome.storage.local.set(patch);
  flashSaved();
}

function bindSwitch(id) {
  $(id).addEventListener("click", () => {
    const on = $(id).getAttribute("aria-checked") !== "true";
    $(id).setAttribute("aria-checked", String(on));
    save({ [id]: on });
  });
}

/** Saved as typed: a wait here would lose what was typed just before the tab closed. */
function bindText(id, parse = (v) => v) {
  $(id).addEventListener("input", () => save({ [id]: parse($(id).value) }));
}

const SWITCHES = ["capture", "sendCookies", "openApp", "videoButton"];
const FIELDS = ["port", "extensions", "largerThanMB", "smallerThanMB", "excludedHosts"];

/** Follows changes made elsewhere while this page is open (popup, keyboard shortcut). */
chrome.storage.onChanged.addListener((changes, area) => {
  if (area !== "local") return;
  for (const [key, { newValue }] of Object.entries(changes)) {
    if (SWITCHES.includes(key)) $(key).setAttribute("aria-checked", String(newValue));
    // The field being typed in keeps its words: this is the echo of its own saving.
    else if (FIELDS.includes(key) && !(document.hasFocus() && document.activeElement === $(key))) $(key).value = newValue;
  }
});

async function init() {
  BR.localize();
  const s = await BR.settings();
  $("port").value = s.port;
  $("extensions").value = s.extensions;
  $("largerThanMB").value = s.largerThanMB;
  $("smallerThanMB").value = s.smallerThanMB;
  $("excludedHosts").value = s.excludedHosts;
  $("capture").setAttribute("aria-checked", String(s.capture));
  $("sendCookies").setAttribute("aria-checked", String(s.sendCookies));
  $("openApp").setAttribute("aria-checked", String(s.openApp));
  $("videoButton").setAttribute("aria-checked", String(s.videoButton));

  SWITCHES.forEach(bindSwitch);
  bindText("extensions");
  bindText("excludedHosts");
  bindText("largerThanMB", (v) => Math.max(0, Number(v) || 0));
  bindText("smallerThanMB", (v) => Math.max(0, Number(v) || 0));
  $("port").addEventListener("change", async () => {
    const p = Number($("port").value);
    if (!Number.isInteger(p) || p < 1024 || p > 65535) {
      $("port").classList.remove("shake");
      void $("port").offsetWidth;
      $("port").classList.add("shake");
      return;
    }
    await save({ port: p });
    refreshStatus();
  });
  $("test").addEventListener("click", async () => {
    const info = await refreshStatus();
    toast(info ? BR.t("optReachable", info.version) : BR.t("optNoAnswer"), info ? "ok" : "err");
  });

  refreshStatus();
}

init();
