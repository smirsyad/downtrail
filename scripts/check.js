// Every check in one command, from any shell:
//
//   node scripts/check.js          everything
//   node scripts/check.js --quick  skip the Rust tests
//
// Extension scripts parse, translation files parse, extension logic behaves, then `cargo test`.
const fs = require("fs"), path = require("path"), vm = require("vm"), assert = require("assert");
const { spawnSync } = require("child_process");

const root = path.join(__dirname, "..");
const read = (file) => fs.readFileSync(path.join(root, file), "utf8");
const list = (dir) => fs.readdirSync(path.join(root, dir));

let failed = 0;
async function check(name, run) {
  try {
    await run();
    console.log("ok    " + name);
  } catch (e) {
    failed++;
    console.log("FAIL  " + name + "\n      " + e.message.replace(/\n/g, "\n      "));
  }
}

/** Parses each file, naming the one that doesn't. */
function each(files, parse) {
  for (const file of files) {
    try {
      parse(read(file), file);
    } catch (e) {
      throw new Error(file + ": " + e.message);
    }
  }
}

/** shared.js as the extension loads it, against a stand-in browser that records cookie queries. */
function loadShared() {
  const asked = [];
  const chrome = { cookies: { getAll: async (q) => (asked.push(q), [{ name: "a", value: "1" }]) } };
  const self = {};
  new Function("self", "chrome", read("extension/shared.js"))(self, chrome);
  return { BR: self.BR, asked };
}

(async () => {
  await check("extension scripts parse", () =>
    each(list("extension").filter((f) => f.endsWith(".js")).map((f) => "extension/" + f), (text, file) => new vm.Script(text, { filename: file })));

  await check("translation files parse", () =>
    each(
      [
        "extension/manifest.json",
        ...list("locales").filter((f) => f.endsWith(".json")).map((f) => "locales/" + f),
        ...list("extension/_locales").map((l) => "extension/_locales/" + l + "/messages.json"),
      ],
      (text) => JSON.parse(text),
    ));

  await check("excluded sites accept pasted addresses", () => {
    const { BR } = loadShared();
    const s = { ...BR.DEFAULTS, excludedHosts: "https://Example.com/path *.foo.org user@bar.net:8080" };
    for (const url of ["https://example.com/a.zip", "https://x.foo.org/a.zip", "https://bar.net/a.zip"]) assert(BR.isExcluded(url, s), url);
    assert(!BR.isExcluded("https://other.com/a.zip", s));
  });

  await check("links typed in a selection keep their own brackets", () => {
    const { BR } = loadShared();
    for (const [typed, link] of [
      ["https://a.org/setup_(x64).exe", "https://a.org/setup_(x64).exe"],
      ["https://a.org/it's.zip',", "https://a.org/it's.zip"],
      ["https://a.org/a.zip).", "https://a.org/a.zip"],
      ["https://a.org/f?x[0]=1]", "https://a.org/f?x[0]=1"],
    ]) assert.strictEqual(BR.trimLink(typed), link);
  });

  await check("private-window downloads stay in the browser", () => {
    const { BR } = loadShared();
    assert(BR.shouldCapture({ url: "https://other.com/a.zip" }, BR.DEFAULTS));
    assert(!BR.shouldCapture({ url: "https://other.com/a.zip", incognito: true }, BR.DEFAULTS));
  });

  await check("a response is a download only when the browser would not show it", () => {
    const { BR } = loadShared();
    const ask = (type, disposition, url = "https://a.com/f/tool.zip") =>
      BR.responseDownload(
        [{ name: "Content-Type", value: type }, { name: "Content-Disposition", value: disposition }, { name: "content-length", value: "42" }],
        url,
      );
    for (const type of ["text/html; charset=utf-8", "image/png", "video/mp4", "application/pdf", "application/json", "application/xhtml+xml", ""]) {
      assert.strictEqual(ask(type, ""), null, type);
    }
    assert.deepStrictEqual(ask("application/zip", ""), { filename: "tool.zip", size: 42 });
    assert.strictEqual(ask("text/plain", 'attachment; filename="notes v2.txt"').filename, "notes v2.txt");
    assert.strictEqual(ask("application/octet-stream", "attachment; filename=a.bin; size=3").filename, "a.bin");
    assert.strictEqual(ask("application/zip", "attachment; filename=\"x.zip\"; filename*=UTF-8''r%C3%A9sum%C3%A9.zip").filename, "résumé.zip");
    assert.strictEqual(ask("application/zip", 'attachment; filename="../../evil.exe"').filename, "evil.exe");
  });

  await check("cookies come from the tab's own cookie store", async () => {
    const { BR, asked } = loadShared();
    await BR.cookieHeader("https://a.com/", "firefox-container-2");
    await BR.cookieHeader("https://a.com/");
    assert.deepStrictEqual(asked, [{ url: "https://a.com/", storeId: "firefox-container-2" }, { url: "https://a.com/" }]);
  });

  await check("video button forgets the last page's streams", () => {
    // videobutton.js runs only inside a page, so take just the part that tracks streams.
    const src = read("extension/videobutton.js");
    const from = src.indexOf("const address"), to = src.indexOf("/** {src, streams, title}");
    assert(from >= 0 && to > from, "videobutton.js changed shape: update the two markers here");
    let now = 1000;
    const entries = [{ name: "https://v/one.m3u8", startTime: 500 }];
    const page = { href: "https://v/1" };
    const streams = new Function("location", "performance", "STREAM", src.slice(from, to) + "; return streamsHere;")(
      page, { now: () => now, getEntriesByType: () => entries }, /\.(m3u8|mpd)(?:[?#]|$)/i);
    assert.deepStrictEqual(streams(), ["https://v/one.m3u8"]);
    page.href = "https://v/2";
    now = 9000;
    assert.deepStrictEqual(streams(), []);
    entries.push({ name: "https://v/two.m3u8", startTime: 8500 });
    assert.deepStrictEqual(streams(), ["https://v/two.m3u8"]);
  });

  if (!process.argv.includes("--quick")) {
    await check("cargo test", () => {
      const run = spawnSync("cargo", ["test"], { cwd: root, stdio: "inherit" });
      assert(!run.error && run.status === 0, run.error ? run.error.message : "see the output above");
    });
  }

  console.log(failed ? `\n${failed} check(s) failed` : "\nAll checks passed");
  process.exitCode = failed ? 1 : 0;
})();
