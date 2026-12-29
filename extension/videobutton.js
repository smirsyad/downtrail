/* Downtrail: a "Download video" button beside the video players on a page. It sits outside the
   player, never over it, and takes its colours and font from the page around it. */
"use strict";

(() => {
  const MIN_W = 300;
  const MIN_H = 160;
  const HEIGHT = 30;
  const GAP = 6;
  const YOUTUBE = /(^|\.)(youtube\.com|youtu\.be|youtube-nocookie\.com)$/i;
  const STREAM = /\.(m3u8|mpd)(?:[?#]|$)/i;

  // The Chrome and Edge stores don't allow downloading from YouTube (as in the popup).
  if (!/Firefox\//.test(navigator.userAgent) && YOUTUBE.test(location.hostname)) return;

  const t = (key, ...subs) => chrome.i18n.getMessage(key, subs) || key;
  const entries = new Map(); // player element -> button
  const embeds = new Map(); // address of a frame that is all player -> what it plays
  const dismissed = new WeakSet();
  let enabled = false;
  let pack = false; // whether the app's video pack is on; asked when a player needs it
  let asked = -Infinity;
  const ASK_AGAIN_MS = 30000; // the app may be started, or the pack turned on, later
  let timer = 0;
  let queued = false;

  /* ---- Theme: the page's own colours. */

  function rgb(css) {
    const m = /^rgba?\(([^)]+)\)/.exec(css || "");
    if (!m) return null;
    const p = m[1].split(/[\s,/]+/).filter(Boolean).map(Number);
    return [p[0], p[1], p[2], p.length > 3 ? p[3] : 1];
  }

  function luminance([r, g, b]) {
    const c = [r, g, b].map((v) => {
      const x = v / 255;
      return x <= 0.04045 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4;
    });
    return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
  }

  function contrast(a, b) {
    const [x, y] = [luminance(a), luminance(b)].sort((p, q) => q - p);
    return (x + 0.05) / (y + 0.05);
  }

  function themeFor(player) {
    let bg = null;
    for (let n = player.parentElement; n && !bg; n = n.parentElement) {
      const c = rgb(getComputedStyle(n).backgroundColor);
      if (c && c[3] > 0.5) bg = c;
    }
    const body = getComputedStyle(document.body || document.documentElement);
    let text = rgb(body.color) || [17, 17, 17, 1];
    // Nothing painted: the browser's own canvas, which is dark when the page's text is light.
    if (!bg) bg = luminance(text) > 0.5 ? [18, 18, 18, 1] : [255, 255, 255, 1];
    if (contrast(text, bg) < 4.5) text = luminance(bg) > 0.18 ? [17, 17, 17, 1] : [240, 240, 240, 1];
    const solid = (c) => `rgb(${c[0]}, ${c[1]}, ${c[2]})`;
    const edge = `rgba(${text[0]}, ${text[1]}, ${text[2]}, 0.28)`;
    return { bg: solid(bg), text: solid(text), edge, font: body.fontFamily || "system-ui, sans-serif" };
  }

  /* ---- What a player plays. */

  // Sites that change video without loading a new page keep the earlier video's playlists in
  // the resource list: only those loaded since the address last changed count.
  const address = () => location.href.split("#")[0];
  let page = address();
  let since = 0;

  function streamsHere() {
    if (address() !== page) {
      page = address();
      // The change is noticed up to a second late, and the new playlist may be in by then.
      since = performance.now() - 1500;
    }
    return performance.getEntriesByType("resource").filter((e) => e.startTime >= since && STREAM.test(e.name)).map((e) => e.name).slice(0, 5);
  }

  /** {src, streams, title} when there is something to send for this <video>, otherwise null. */
  function playable(video) {
    if (video.mediaKeys) return null; // protected (DRM): nothing that could be saved
    if (video.muted && video.loop && !video.controls) return null; // decoration, not a player
    let src = video.currentSrc || video.src || "";
    if (!src) return null;
    const title = document.title || "";
    if (/^https?:/i.test(src) && !STREAM.test(src)) return { src: src.split("#")[0], streams: [], title };
    const streams = STREAM.test(src) && /^https?:/i.test(src) ? [src] : streamsHere();
    if (!streams.length && !pack) {
      askPack();
      return null;
    }
    return { src: "", streams, title };
  }

  function askPack() {
    if (performance.now() - asked < ASK_AGAIN_MS) return;
    asked = performance.now();
    chrome.runtime.sendMessage({ type: "videoCan" }).then((r) => {
      pack = !!(r && r.video);
      schedule();
    }, () => {});
  }

  /** The player around a <video>: the outermost wrapper of about its size (controls and all). */
  function playerOf(video) {
    let box = video;
    const r = video.getBoundingClientRect();
    for (let n = video.parentElement; n && n !== document.body && n !== document.documentElement; n = n.parentElement) {
      const p = n.getBoundingClientRect();
      if (Math.abs(p.width - r.width) > 4 || p.height < r.height - 4 || p.height > r.height + 90) break;
      box = n;
    }
    return box;
  }

  /* ---- The button. */

  const still = () => matchMedia("(prefers-reduced-motion: reduce)").matches;

  function make(player) {
    const host = document.createElement("div");
    host.style.cssText = "all:initial;position:fixed;z-index:2147483646;display:none;";
    const root = host.attachShadow({ mode: "closed" });
    root.innerHTML = `<style>
      .bar { display: flex; height: ${HEIGHT}px; border: 1px solid var(--edge); border-radius: 4px;
             background: var(--bg); color: var(--text); overflow: hidden; box-sizing: border-box;
             animation: in 0.25s cubic-bezier(0.2, 0.8, 0.2, 1) backwards; }
      @keyframes in { from { opacity: 0; transform: translateY(4px); } }
      button { all: unset; box-sizing: border-box; overflow: hidden; display: flex; align-items: center; gap: 7px; cursor: pointer; padding: 0 11px;
               font: 500 13px/1 var(--font); white-space: nowrap; transition: background-color 0.15s ease; }
      button:hover { background: color-mix(in srgb, var(--text) 9%, transparent); }
      button:active { background: color-mix(in srgb, var(--text) 18%, transparent); }
      button:focus-visible { outline: 2px solid var(--text); outline-offset: -3px; }
      .hide { padding: 0 9px; border-left: 1px solid var(--edge); }
      svg { width: 14px; height: 14px; flex: none; }
      @media (prefers-reduced-motion: reduce) { .bar { animation: none; } button { transition: none; } }
    </style>
    <div class="bar">
      <button class="get" type="button">
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 3v12M7 10l5 5 5-5M5 21h14"/></svg>
        <span role="status"></span>
      </button>
      <button class="hide" type="button">
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18"/></svg>
      </button>
    </div>`;
    const bar = root.querySelector(".bar");
    const get = root.querySelector(".get");
    const label = get.querySelector("span");
    const hide = root.querySelector(".hide");
    label.textContent = t("vidDownload");
    hide.title = t("vidHide");
    hide.setAttribute("aria-label", t("vidHide"));
    const entry = { host, bar, label, info: null, pageUrl: location.href, back: 0 };
    // The page's own click handlers (players pause on any click) don't hear these.
    for (const type of ["click", "mousedown", "mouseup", "pointerdown", "pointerup", "keydown", "keyup", "dblclick"]) {
      host.addEventListener(type, (e) => e.stopPropagation());
    }
    hide.addEventListener("click", () => {
      const gone = () => {
        dismissed.add(player);
        schedule();
      };
      if (still()) return gone();
      bar.animate([{ opacity: 1 }, { opacity: 0, transform: "translateY(4px)" }], { duration: 180, easing: "ease-in", fill: "forwards" }).onfinish = gone;
    });
    // New words without a snap: the button and its right-aligned place ease to the new width.
    const say = (text) => {
      if (label.textContent === text) return;
      const from = get.offsetWidth;
      const left = host.style.left;
      label.textContent = text;
      place(entry, player);
      if (still()) return;
      const timing = { duration: 220, easing: "ease-out" };
      if (from) get.animate([{ width: `${from}px` }, { width: `${get.offsetWidth}px` }], { ...timing });
      if (left && host.style.left !== left) host.animate([{ left }, { left: host.style.left }], timing);
      label.animate([{ opacity: 0 }, { opacity: 1 }], timing);
    };
    get.addEventListener("click", async () => {
      if (get.disabled) return;
      get.disabled = true;
      let res;
      try {
        res = await chrome.runtime.sendMessage({ type: "videoSend", ...entry.info, pageUrl: entry.pageUrl });
      } catch {
        res = null;
      }
      get.disabled = false;
      say(res && res.ok ? t(res.started ? "toastStarted" : "toastSent") : (res && res.message) || t("errFailed"));
      clearTimeout(entry.back);
      entry.back = setTimeout(() => {
        say(t("vidDownload"));
        schedule();
      }, 3000);
    });
    document.documentElement.append(host);
    return entry;
  }

  /** Above the player's right edge; else below it; else beside it; else not shown at all. */
  function place(entry, player) {
    const r = player.getBoundingClientRect();
    const { host, bar } = entry;
    const seen = r.bottom > 40 && r.top < innerHeight - 40 && r.right > 0 && r.left < innerWidth;
    if (!seen || document.fullscreenElement) {
      host.style.display = "none";
      return;
    }
    host.style.display = "block";
    const w = bar.offsetWidth;
    const inside = (x) => Math.max(4, Math.min(x, innerWidth - w - 4));
    let at = null;
    if (r.top - HEIGHT - GAP >= 0) at = [inside(r.right - w), r.top - HEIGHT - GAP];
    else if (r.bottom + GAP + HEIGHT <= innerHeight) at = [inside(r.right - w), r.bottom + GAP];
    else if (r.right + GAP + w <= innerWidth) at = [r.right + GAP, Math.max(GAP, r.top)];
    else if (r.left - GAP - w >= 0) at = [r.left - GAP - w, Math.max(GAP, r.top)];
    if (!at) {
      host.style.display = "none";
      return;
    }
    host.style.left = `${Math.round(at[0])}px`;
    host.style.top = `${Math.round(at[1])}px`;
  }

  function show(player, info, pageUrl, wanted) {
    if (dismissed.has(player)) return;
    let entry = entries.get(player);
    if (!entry) {
      entry = make(player);
      entries.set(player, entry);
    }
    entry.info = info;
    entry.pageUrl = pageUrl;
    const theme = themeFor(player);
    for (const [k, v] of Object.entries(theme)) entry.bar.style.setProperty(`--${k}`, v);
    wanted.add(player);
    place(entry, player);
  }

  /** A frame that is nothing but the player has no room of its own: the page around it shows it. */
  function fillsFrame(r) {
    return window !== window.top && r.width >= innerWidth * 0.9 && r.height >= innerHeight * 0.8;
  }

  const samePage = (a, b) => {
    try {
      const x = new URL(a);
      const y = new URL(b);
      return x.origin === y.origin && x.pathname === y.pathname;
    } catch {
      return false;
    }
  };

  /** The frames showing `url`. Players can differ only after the "?", so the whole link has to
   *  match; by path alone only when there is nothing to mix it up with (a player may add to its
   *  own address once loaded). */
  function framesOf(url) {
    const near = [...document.querySelectorAll("iframe[src]")].filter((frame) => {
      const r = frame.getBoundingClientRect();
      return r.width >= MIN_W && r.height >= MIN_H && samePage(frame.src, url);
    });
    const bare = (u) => u.split("#")[0];
    const exact = near.filter((frame) => bare(frame.src) === bare(url));
    if (exact.length) return exact;
    const alone = near.length === 1 && [...embeds.keys()].filter((u) => samePage(u, url)).length === 1;
    return alone ? near : [];
  }

  function scan() {
    queued = false;
    const wanted = new Set();
    if (enabled) {
      for (const video of document.querySelectorAll("video")) {
        const r = video.getBoundingClientRect();
        if (r.width < MIN_W || r.height < MIN_H || getComputedStyle(video).visibility === "hidden") continue;
        const info = playable(video);
        if (!info) continue;
        if (fillsFrame(r)) {
          chrome.runtime.sendMessage({ type: "videoFrame", info }).catch(() => {});
          continue;
        }
        show(playerOf(video), info, location.href, wanted);
      }
      for (const [url, info] of embeds) {
        for (const frame of framesOf(url)) show(frame, info, url, wanted);
      }
    }
    for (const [player, entry] of entries) {
      if (wanted.has(player) && !dismissed.has(player)) continue;
      entry.host.remove();
      entries.delete(player);
    }
  }

  function schedule() {
    if (queued) return;
    queued = true;
    requestAnimationFrame(scan);
  }

  function setEnabled(on) {
    enabled = on;
    clearInterval(timer);
    // Players come and go without a page load; looked for once a second while the tab is seen.
    if (on) timer = setInterval(() => document.visibilityState === "visible" && schedule(), 1000);
    schedule();
  }

  addEventListener("scroll", () => entries.size && schedule(), { capture: true, passive: true });
  addEventListener("resize", () => entries.size && schedule(), { passive: true });
  document.addEventListener("fullscreenchange", schedule);
  if (window === window.top) {
    chrome.runtime.onMessage.addListener((msg) => {
      if (msg && msg.type === "videoFrame") {
        embeds.set(msg.frameUrl, msg.info);
        schedule();
      }
    });
  }
  chrome.storage.onChanged.addListener((changes) => {
    if (changes.videoButton) setEnabled(changes.videoButton.newValue !== false);
  });
  chrome.storage.local.get({ videoButton: true }).then((s) => setEnabled(s.videoButton !== false));
})();
