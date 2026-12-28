# 開発

[← README](../README.ja.md)

## ビルド

```sh
cargo run --release
cargo test
node scripts/check.js   # すべて：cargo test に加え、拡張機能と翻訳のチェック
```

既定の MSVC ツールチェーン（Visual Studio Build Tools をインストール済み）なら追加の設定は不要です。`x86_64-pc-windows-gnu` ツールチェーンでは、MinGW-w64 をインストールし（例：`winget install BrechtSanders.WinLibs.POSIX.MSVCRT`）、[.cargo/config.example.toml](../.cargo/config.example.toml) を `.cargo/config.toml` にコピーしてパスを記入してください。

アプリのデータ（ダウンロード一覧、キュー、設定）は `%APPDATA%\Downtrail\Downtrail\data\state.json`（ポータブルモードでは exe の隣の `data\`）に保存されます。ダウンロード中は 15 秒ごとに隣の小さな `progress.json` に進捗を書き込むので、毎回履歴全体を書き直すことはありません。

### インストーラー

```powershell
winget install JRSoftware.InnoSetup   # 最初に一度だけ。Inno Setup 6.7 以降が必要
scripts\build-installer.ps1           # リリース版 exe をビルドし、dist\Downtrail-<バージョン>-setup-x64.exe を作成
```

インストーラー（[installer/downtrail.iss](../installer/downtrail.iss)）は：

- 管理者権限を求めずに現在のユーザー向けにインストールします（`%LOCALAPPDATA%\Programs\Downtrail`）。選べば全ユーザー向けに Program Files へインストールすることもできます。
- アプリの通知 ID を持つスタートメニューのショートカット（必要ならデスクトップにも）を作成し、Windows の通知とタスクバーのグループ化が正しく働くようにします。
- 8 言語に対応し、Windows のライト / ダークモードに従います。
- 更新やアンインストールの前に、起動中の Downtrail に保存して終了するよう求めます。
- アンインストール時に、ダウンロード一覧と設定も削除するかを尋ねます（ダウンロードしたファイルには一切触れません）。

サイレントインストール：`Downtrail-<バージョン>-setup-x64.exe /VERYSILENT /CURRENTUSER`。インストーラーとポータブル zip には [THIRD-PARTY-LICENSES.txt](../THIRD-PARTY-LICENSES.txt) が含まれます（設定 → バージョン情報 から開けます）。依存関係が変わったら `python scripts/gen-third-party-licenses.py` で作り直してください。インストーラーのウィザード画像は `scripts\render-installer-art.ps1` がロゴから生成します。

## コードの構成

```
assets/            logo (SVG source, window PNG, .exe ICO)
build.rs           embeds the icon and version info into the .exe
examples/
  gen_icons.rs     renders the SVG into every icon size
extension/         browser extension (manifest, background, popup, options, icons)
installer/         Inno Setup script, wizard artwork, Indonesian and Chinese installer translations
docs/              GitHub Pages site (privacy policy) and README screenshots
locales/           UI text, one JSON file per language
scripts/           installer, extension packaging, store art and third-party license scripts
store/             browser store listing, privacy policy, store images
winget/            winget package manifests
src/
  main.rs          start-up: renderer choice and fallback, single instance, command-line links
  engine.rs        download engine: segments, splitting, scheduling, retries, limiters, queues,
                   network/disk/power guards, updates, persistence, export/import, per-download log
  engine_tests.rs  end-to-end tests against a local HTTP server
  integration.rs   localhost endpoint used by the extension and the command line
  checksum.rs      finding a download's published checksum (headers, checksum files, GitHub)
  ftp.rs           minimal FTP client for downloads (login, size, resume, passive data)
  logins.rs        saved site logins (Windows Credential Manager)
  model.rs         records, segments, queues, settings, categories, site rules
  dropzone.rs      links from dropped files, .url shortcuts and text
  notify.rs        Windows notifications
  autostart.rs     Start with Windows (per-user Run entry)
  win32.rs         Windows calls: tray window, taskbar progress and buttons, jump list, file icons,
                   disk space, metered/battery state
  i18n.rs          languages and translation lookup
  perf.rs          BYTERUSH_PERF timing log
  util.rs          formatting, file names, positional writes
  ui/              animation system, theme, widgets, list, sidebar, details panel, dialogs, toasts, tray
```

（コードの構成は、コード内のコメントと同じく英語のままにしています。）

<a id="packaging-for-the-stores"></a>
## ストア向けのパッケージ化

```powershell
powershell -ExecutionPolicy Bypass -File scripts\package-extension.ps1
```

`dist\` に、それぞれのストアが求める manifest を持つ 2 つの zip が作られます。

| ファイル | アップロード先 | manifest の違い |
|---|---|---|
| `downtrail-extension-chrome-<バージョン>.zip` | Chrome ウェブストア、Microsoft Edge アドオン | `background.service_worker` のみ。Firefox 用のキーは削除 |
| `downtrail-extension-firefox-<バージョン>.zip` | addons.mozilla.org | `background.scripts`、アドオン ID、`data_collection_permissions: none` |

アップロードのたびに `extension/manifest.json` の `version` を上げてください。ストアは一度受け付けたバージョンを拒否します。

## ストアの掲載情報

[store/](../store) には申請に必要なものがすべてあります：[掲載文、権限の説明、データ利用に関する回答](../store/listing.md)、[プライバシーポリシー](../store/privacy-policy.md)（公開用の [HTML 版](../store/privacy-policy.html) も）、`store/assets` の画像（1280×800 のスクリーンショット 5 枚、440×280 と 1400×560 のプロモーション画像、ストア用アイコン）。画像は `store/src/*.html` から `scripts\render-store-assets.ps1` で生成します。

<a id="performance"></a>
## パフォーマンス

Downtrail は、履歴が長くなっても速さを保つように作られています。6〜12 か月分の重い使い方を模したデータ（10,000 件と 30,000 件のダウンロード、未完了のものはログ付き）で、Windows 11 上で 0.2.8 以降に計測しました。

| | 10,000 件 | 30,000 件 |
|---|---|---|
| 起動からウィンドウ表示まで | 約 0.3 秒 | 約 0.3〜1.0 秒 |
| 1 フレームあたりのアプリの処理 | 0.7〜1.1 ミリ秒 | 0.9〜1.5 ミリ秒 |
| アイドル時の CPU（前面 / 最小化） | 約 0〜1% / 0% | 約 0〜1% / 0% |
| 3 件ダウンロード中の CPU（前面 / 背面） | 1 コアの約 22〜25% / 約 7% | 約 25% / 約 6% |
| 状態ファイル / 保存時間 | 3.9 MB / 18 ミリ秒 | 11.8 MB / 49 ミリ秒 |

工夫：
- **差分更新の行：** 一覧は表示行をキャッシュし、実行中または変化したダウンロードだけを読み直します（[src/ui/rows.rs](../src/ui/rows.rs)）。アプリ全体の変更カウンターが「何も変わっていない」ことを知らせるので、長い履歴でもフレームごとの負担はありません。絞り込み、並べ替え、サイドバーの件数は、関係するものが変わったときだけ計算し直し、アニメーションは画面上の行だけに行います。
- **フレームの間隔：** 何かが動いている間だけ描き続け、前面では最大 60 fps、背面では 30 fps に抑えます。最小化中やトレイにあるときは何も描画しません。ダウンロードは続き、ウィンドウを戻したときに追いつきます（ダウンロード 1 件を実行中のトレイ状態で CPU 0.3% を計測）。
- **ビジーウェイトしないトレイ：** 「トレイに最小化」はウィンドウを隠すのではなく、最小化してタスクバーのボタンを消します。隠すと、Windows が隠れたウィンドウには送らない再描画を eframe が CPU 100% で待ち続けてしまうためです。
- **レンダラー：** GPU が対応していれば wgpu の Vulkan、そうでなければ Direct3D 12（使える GPU のない PC や仮想マシンでは Windows のソフトウェアレンダラー WARP を含む）、最後に OpenGL を使います。Windows の OpenGL ドライバーは表示を待つ間ビジーウェイトするため（120 fps で約 100%、他の方式では 1 コアの約 22% と計測）、予備としてだけ使います。レンダラーが起動できなければ、Downtrail は次のレンダラーで自身を起動し直します。グラフィックチップを 2 つ持つノート PC では内蔵 GPU を要求し、専用 GPU を休ませておきます。
- **メモリ：** ウィンドウ表示中は約 200 MB（タスクマネージャー。30,000 件では約 260 MB）、最小化中やトレイでは 2〜20 MB で、使っていないメモリは Windows に返します。フォントはメモリにコピーせず、必要なときにディスクから読みます。
- **ディスクへの書き込み：** 各接続は最大 256 KB をバッファーし、少なくとも 150 ミリ秒ごとに非同期スレッドの外で書き込みます。高速な接続が多くても、小さな書き込みが何千回も発生しません。
- **保存：** 完了したダウンロードは部分ごとの情報を捨て、状態ファイルはコンパクトな JSON で、保存は非同期スレッドの外で行います。実行中のダウンロードの進捗は 15 秒ごとに保存されるので、クラッシュしても失うものはわずかです。

診断（環境変数）：
- `BYTERUSH_PERF=<ファイル>` は 5 秒ごとに、区間ごとの時間（平均、p95、最大）と再描画の原因を `<ファイル>` に追記します。
- `BYTERUSH_RENDERER=glow|vulkan|dx12` はレンダラーを指定します。`BYTERUSH_SOFTWARE=1` は Windows のソフトウェアレンダラーを使います。
- `BYTERUSH_DATA_DIR=<フォルダー>` は、そのフォルダーにデータを置いた独立したコピーを、インストール済みの Downtrail に触れずに並べて起動します（起動中のインスタンスへの引き渡しも、Windows と同時に起動の変更もしません）。テストや計測に便利です。
- `BYTERUSH_PERF` を設定すると、起動の各段階、フレーム間隔（`ui.frame_gap`）、遅れたフレーム（「hitch」）も記録されます。
- `BYTERUSH_BENCH_STATE=<state.json> cargo test --release bench_history -- --ignored --nocapture` は、指定した履歴の読み込みと保存の時間を計測します。

## 言語

UI のテキストは [locales/](../locales) にあり、言語ごとに 1 つの JSON ファイルで、ビルド時に埋め込まれます。言語を追加するには：

1. `locales/en.json` を `locales/<コード>.json` にコピーし、値を翻訳します。`{プレースホルダー}` はすべて残してください。
2. [src/i18n.rs](../src/i18n.rs) の `Language` に項目を追加します（`ALL`、`native_name`、`source`、`detect`）。
3. `cargo test` を実行します。キーの不足、余分、空、または英語と異なるプレースホルダーがあるとテストが失敗します。

中国語と日本語では Windows 標準のフォント（Microsoft YaHei、Yu Gothic）を予備として使うため、これらの文字を含むファイル名はどの表示言語でも正しく表示されます。

## ブランド

ロゴは、スピードラインを引きながら勢いよく落ちてトレイに着地するダウンロード矢印で、紫 → 青 → シアンのグラデーション（`#8B5CFF → #5B7CFF → #17C3F2`）です。

- ソース：[assets/icon.svg](../assets/icon.svg)
- アプリ内では、待機中はアイコンの画像を表示し、ダウンロード中はラインが下へ流れるベクター描画（[src/ui/widgets.rs](../src/ui/widgets.rs) `paint_logo`）に切り替わります。ダウンロード中はロゴと文字ロゴの背後に「ワープ」する星空が流れます。星は矢印から飛び出し、速度が上がるほど速く、接続が増えるほど数が増えます。
- 文字ロゴは、テキスト色の「Down」とアクセント色の「trail」で構成され、設定で選んだアクセント色に合わせて変わります。ブランドのグラデーションはロゴだけに使われます。
- それ以外の画面は落ち着いた見た目です。サイドバーのアイコンは単色（選択中の項目だけアクセント色）で、色は進捗、動作中を示す点、状態バッジなど状態の表示に使われます。
- 既定のアクセント色は「Downtrail」インディゴ（`#6270FF`）です。

SVG を編集したあと、すべてのアイコン（ウィンドウ、`.exe`、拡張機能）を作り直すには：

```sh
cargo run --example gen_icons --features icons
```
