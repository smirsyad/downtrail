<p align="center"><a href="README.md">English</a> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.es.md">Español</a> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <a href="README.zh-CN.md">简体中文</a> · <b>日本語</b></p>

<p align="center"><img src="assets/readme/logo.svg" width="112" alt="Downtrail のロゴ"></p>

<h1 align="center">Downtrail</h1>
<p align="center">アニメーションするインターフェースと連携ブラウザー拡張機能を備えた、高速なマルチ接続ダウンロードマネージャー（デスクトップ向け）。</p>

Downtrail は Rust で書かれています。機能は [AB Download Manager](https://github.com/amir1376/ab-download-manager) を参考にし、デザインは独自です。UI は **egui/eframe**、通信は **tokio** + **reqwest**（rustls による TLS）で作られています。

バージョン 0.3.0 までは **ByteRush** という名前でした。更新してもダウンロード一覧と設定はそのまま引き継がれます。

## ダウンロード

Windows 10 / 11（x64）向け Downtrail 0.4.3。

<table>
  <tr>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.3/Downtrail-0.4.3-setup-x64.exe"><img src="assets/readme/installer.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.3/Downtrail-0.4.3-setup-x64.exe">インストーラー</a></b><br>
      <sub>8.2 MB。スタートメニューと「送る」に Downtrail を追加します。設定 → バージョン情報 から更新できます。</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.3/Downtrail-0.4.3-windows-x64.zip"><img src="assets/readme/portable.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.3/Downtrail-0.4.3-windows-x64.zip">ポータブル zip</a></b><br>
      <sub>8.8 MB。インストール不要：展開して Downtrail.exe を実行します。USB メモリで使う場合は、同じ場所に <code>portable</code> という名前の空のファイルを置きます。</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://addons.mozilla.org/firefox/addon/downtrail/"><img src="assets/readme/browser-extension.svg" width="64" alt=""></a><br>
      <b><a href="https://addons.mozilla.org/firefox/addon/downtrail/">Firefox アドオン</a></b><br>
      <sub>Firefox Add-ons から入手できます。Chrome、Edge などの Chromium 系ブラウザーでは<a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.3/downtrail-extension-chrome-0.1.12.zip">拡張機能の zip</a>（<a href="#install-unpacked">インストール方法</a>）を使います。</sub>
    </td>
  </tr>
</table>

インストール済みの場合は、設定 → バージョン情報 → **今すぐ更新** で最新版が同じ場所にインストールされます。以前のバージョンとチェックサムは[リリースページ](https://github.com/smirsyad/downtrail/releases)にあります。

## 主な機能の紹介

- **速い。** 1 ファイルあたり最大 32 本の接続。終わった接続は残りで最大の区間の半分を引き継ぐので、遊んでいる接続はありません。再起動後も、ネットワークが切れたあとも、ダウンロードは続きます。
- **動画。** HLS と DASH のストリームは追加なしでダウンロードできます。任意の動画パックで YouTube などの動画サイトにも対応し、画質とサイズが一覧に出て、プレイリストは一覧から選べます。
- **ブラウザー拡張機能。** Chrome、Edge、Firefox がページの Cookie と一緒にダウンロードを送り、ページが再生する動画とストリームを一覧にし、選択したテキスト内のリンクも送ります。
- **キューとスケジューラ。** キューはいくつでも作れて、それぞれに時間を設定できます。キューごと、ダウンロードごとの速度制限、決めた時間帯の制限、1 件だけの開始時刻にも対応します。
- **保存したものを確認。** サイトが公開しているチェックサムを見つけてファイルを検証します。任意で Microsoft Defender のスキャンと、SmartScreen が引き続き確認できる Mark of the Web も付けます。
- **何でも追加。** たくさんのリンクの貼り付け、範囲指定（`photo[001-120].jpg`）、FTP、Google ドライブ・Dropbox・SharePoint の共有リンクに対応。サイズとフィルターボックスのある一覧から、欲しいものにチェックを付けます。
- **終わったあとも整理。** `.zip`、`.7z`、`.rar`、`.tar` を展開。カテゴリ、タグ、保存したビュー、ダウンロードごとの「完了したら」の動作、そして `Ctrl+K` でどのコマンドも検索できます。
- **プライベート。** アカウントも分析もありません。使用状況は PC の中だけに残り、サイトのパスワードは Windows の資格情報マネージャーに保存され、動画パックはオンにするまでオフのままです。
- **軽い。** ウィンドウを開いて約 200 MB、トレイでは 2〜20 MB。一覧に 30,000 件あっても軽快です（[数値](docs/development.ja.md#performance)）。
- **毎日使うために。** 8 つのテーマ、起きたことを伝える動き（「動きを減らす」で止まります）、7 つの言語、スクリーンリーダー対応、ポータブルモード。
- **ひと目でわかる。** リスト脇のラインが、各ダウンロードの状態を示します。確認や展開の処理中、再試行待ち、開始時刻までのカウントダウン、画面外で進行中などです。完了したものには所要時間と平均速度が表示され、完了音も任意で鳴らせます。

すべての機能は[機能](docs/features.ja.md)にまとめています。

<p align="center"><a href="docs/video/downtrail-highlights.mp4"><img src="docs/video/preview.webp" alt="60 秒の Downtrail 紹介：1 接続と 8 接続の比較、トレイル線に沿った一覧、詳細パネル、動画の画質選択、ページ内の全ファイル、キューとスケジューラー、ダウンロード使用量、ダークとライトの切り替え。動画内の文字は英語です。" width="800"></a></p>
<p align="center"><a href="docs/video/downtrail-highlights.mp4">音声付きで見る（MP4、60 秒）</a></p>

## スクリーンショット

<p align="center"><img src="docs/screenshots/main-dark.png" alt="ダークテーマ Graphite の Downtrail メイン画面：3 件のダウンロードがそれぞれ約 8.1 MB/s で進行中。一覧には失敗・一時停止・キュー待ち・完了のダウンロード、サイドバーにはライブラリ、カテゴリ、タグ、保存したビュー、使用量カード、詳細パネルには速度グラフと 8 本の接続が表示されている。" width="100%"></p>

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/new-download.png" alt="「新しいダウンロード」ダイアログ：確認済みのリンク（3.19 GB、再開可能、マルチ接続）と、ファイル名、保存先、接続数・開始時刻・キューを選べる「その他のオプション」。"></td>
    <td width="50%"><img src="docs/screenshots/context-menu.png" alt="完了したダウンロードの右クリックメニュー。各項目にアイコンとショートカットキーが付いている。"></td>
  </tr>
  <tr>
    <td align="center">開始前にリンクを確認。完了したときの動作も選べます</td>
    <td align="center">右クリックで、そのダウンロードに使える操作を表示。コピー操作は一か所に</td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/screenshots/usage.png" alt="過去 30 日間のダウンロード量：合計、1 日平均、日ごとの棒グラフ、よく使うサイト、ファイルの種類、多い時間帯。"></td>
    <td width="50%"><img src="docs/screenshots/settings.png" alt="検索欄と、全般、ネットワーク、外観、連携、ルール、動画、バージョン情報のタブがある設定画面。全般タブは見出しで区切られている。アプリ（言語、ウィンドウを閉じたときの動作、Windows と同時に起動、コピーしたリンク）、続いてファイルの保存。"></td>
  </tr>
  <tr>
    <td align="center">どれだけ、どこから、何を、いつダウンロードしたか</td>
    <td align="center">回線が切れても再開し、失敗したダウンロードを再試行。サイトのルールには専用のタブ</td>
  </tr>
  <tr>
    <td colspan="2"><img src="docs/screenshots/main-light.png" alt="ライトテーマ Daylight のメイン画面。3 件のダウンロードが進行中で、詳細パネルが開いている。"></td>
  </tr>
  <tr>
    <td colspan="2" align="center">ライトとダークの 8 テーマ（画像は Daylight）</td>
  </tr>
</table>

<a id="browser-extension"></a>
## ブラウザー拡張機能

[extension/](extension) フォルダーには、Chrome、Edge、Brave、Opera などの Chromium 系ブラウザー向けの Manifest V3 拡張機能があります。Firefox（140 以降）では、Service Worker の代わりにバックグラウンドスクリプトを使うパッケージを使います（後述）。

できること：

- **ダウンロードの引き継ぎ。** 一覧にある種類（zip、exe、mp4、pdf…）のリンク、または 25 MB を超えるファイルのリンクをクリックすると、ブラウザーのダウンロードを取り消し、ページの Cookie とともに Downtrail の *新しいダウンロード* ダイアログで開きます。アプリが起動していなければ、ブラウザーが通常どおりダウンロードします。
- **右クリックメニュー。** *Downtrail でリンクをダウンロード*、*Downtrail でメディアをダウンロード*（画像、動画、音声）、*このページのすべてのリンクをダウンロード…*
- **ポップアップ。** 接続状態、引き継ぎのオン / オフ、リンクを送る入力欄、現在のページのダウンロード可能なリンクをすべて送るボタンがあります。
- **このページの動画とストリーム。** ページで再生されている動画ファイル（埋め込みプレーヤー内も含む）と、ページが分割して読み込むストリーム（HLS・DASH）を一覧にし、それぞれにダウンロードボタンを付けます。ストリームは Downtrail 自身が取得します。動画パックがオンのときは、**このページの動画を送る** でページのリンクを送り、Downtrail に動画を探させます。Chromium 系ブラウザーでは YouTube でこのボタンを隠し、Firefox では表示します。
- **「動画をダウンロード」ボタン。** ページの各動画プレーヤーの横に、重ならないように、ページの色で表示します。× で隠せ、オプションでオフにできます。Chromium 系ブラウザーでは YouTube に表示しません。
- **選択範囲のリンク。** リンクを含む文字列を選択して右クリックし、*選択範囲のリンクをダウンロード* を選びます。
- **ページ上のチェックサム。** リンク 1 つ、またはページ上のすべてのリンクを送るとき、各リンクの横やファイル名を含む行に表示されたチェックサムをページから探し、そのハッシュだけを渡して、Downtrail が完了したファイルを検証できるようにします。どのハッシュがどのファイルのものか判断できない場合（横に複数ある、2 つのリンクで共有されているなど）、そのファイルにはチェックサムを付けません。
- **オプションページ。** アプリのポート、ファイルの種類、サイズのしきい値、除外するサイト、Cookie の共有を設定できます。

<a id="install-unpacked"></a>
### インストール（パッケージ化せずに）

**Chrome / Edge / Brave**
1. `chrome://extensions`（または `edge://extensions`）を開きます。
2. **デベロッパーモード** をオンにします。
3. **パッケージ化されていない拡張機能を読み込む** をクリックし、フォルダーを選びます。先にリリースの[拡張機能の zip](https://github.com/smirsyad/downtrail/releases/download/v0.4.3/downtrail-extension-chrome-0.1.12.zip) を展開するか、リポジトリの `extension` フォルダーを使います。
4. Downtrail のアイコンをツールバーに固定します。

**Firefox**

[Firefox Add-ons](https://addons.mozilla.org/firefox/addon/downtrail/) からインストールしてください。ソースからビルドしたものを試す場合：
1. `about:debugging#/runtime/this-firefox` を開きます。
2. `scripts\package-extension.ps1` を実行し（[パッケージ化](docs/development.ja.md#packaging-for-the-stores)を参照）、**Load Temporary Add-on…** をクリックして `dist\downtrail-extension-firefox-<バージョン>.zip` を選びます。
3. サイトへのアクセス許可を求められたら許可してください。拡張機能がアプリにつながり、Cookie を読めるようになります。

拡張機能は `http://127.0.0.1:15160` でアプリと通信します。アプリでポートを変更した場合（設定 → 連携）は、拡張機能のオプションでも変更してください。

### プライバシー

- リンクと Cookie は、お使いのコンピューター上のアプリ（`127.0.0.1`）にだけ送られます。
- Cookie はリンクを 1 つ送るときだけ、そのリンクのサイトの分だけ送られ、オプションでオフにできます。
- ページからは、送るリンクのチェックサムだけが渡され、ページの本文が送られることはありません。
- ダウンロードが完了すると、アプリは保存データからそのダウンロードの Cookie を削除します。
- アプリで確認しない限り、何もダウンロードされません。

<a id="using-the-app"></a>
## アプリの使い方

- **追加**：`Ctrl+N`、**追加** ボタン、ウィンドウ内のどこかにリンクを貼り付ける（`Ctrl+V`）、またはリンクやリンクファイルをドロップ
- **ダイアログから開始**：`Ctrl+Enter`
- **検索**：`Ctrl+F`
- **選択**：クリック、`Ctrl`+クリック、`Shift`+クリック、`Ctrl+A`。矢印キー、`Home`、`End`、`PgUp`、`PgDn` で移動、`Shift` + 矢印キーで範囲を広げる
- **Enter** または **ダブルクリック** で完了したファイルを開く（実行中なら一時停止 / 再開）、**Space** で選択項目を一時停止 / 再開、**Ctrl+C** でリンクをコピー
- **Delete** で選択項目を一覧から削除（ファイルは残る）、**Shift+Delete** でファイルも削除
- **Ctrl+K** でコマンドパレット、**Ctrl+D** で詳細パネルの表示 / 非表示、**Ctrl+Q** でキュー、**Ctrl+,** で設定。**Ctrl +**、**Ctrl −**、**Ctrl 0** で表示サイズを変更
- 行をサイドバーのキューに **ドラッグ** すると移動できます。完了したファイルをウィンドウの外へドラッグすると、エクスプローラーや他のアプリに渡せます
- 行を **右クリック** すると、開く、フォルダーで表示、ログを表示、再開、一時停止、リンクを更新、再ダウンロード、キューへ移動、速度制限、リンクをコピー、ファイルを再検証、チェックサムをコピー、削除
- **F1**（または `?`）ですべてのショートカットを表示

コマンドラインやスクリプトから：

```sh
Downtrail.exe --add https://example.com/file.zip      # リンク 1 つ（--add を繰り返すと複数）
Downtrail.exe links.txt                               # テキストファイルや .url ショートカット内のすべてのリンク
curl -X POST http://127.0.0.1:15160/add -d '{"url":"https://example.com/file.zip"}'
```

Downtrail が起動中ならリンクはそちらに送られ、起動していなければ「新しいダウンロード」ダイアログにリンクを入れた状態で起動します。インストーラーはエクスプローラーの **送る** メニューにも Downtrail を追加します（`.url` ショートカットやリンク一覧を選択 → 送る → Downtrail）。

## もっと見る

- [機能](docs/features.ja.md)：Downtrail ができることを分野別にすべて掲載
- [開発](docs/development.ja.md)：ソースからのビルド、インストーラー、コードの構成、拡張機能のパッケージ化、パフォーマンスの数値、言語の追加、ブランド

## ライセンス

[MIT](LICENSE)
