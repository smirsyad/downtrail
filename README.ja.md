<p align="center"><a href="README.md">English</a> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.es.md">Español</a> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <a href="README.zh-CN.md">简体中文</a> · <b>日本語</b></p>

<h1 align="center"><img src="assets/readme/banner.svg" width="800" alt="Downtrail"></h1>
<p align="center">公開されているチェックサムを検証し、アカウントなしでスマホから操作できる、Windows 10/11 向けの無料・オープンソースのダウンロードマネージャー。高速なマルチ接続ダウンロード、HLS/DASH と動画サイトに対応し、Firefox、Chrome、Edge 用の拡張機能と Android 版リモコンがあります。</p>

<p align="center"><a href="#ダウンロード"><b>ダウンロード</b></a> · <a href="#ダウンロードをスマホで"><b>スマホで操作</b></a> · <a href="#主な機能の紹介"><b>主な機能の紹介</b></a> · <a href="#スクリーンショット"><b>スクリーンショット</b></a> · <a href="#ブラウザー拡張機能"><b>ブラウザー拡張機能</b></a> · <a href="#アプリの使い方"><b>アプリの使い方</b></a></p>

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## ダウンロード

Windows 10 / 11 向け Downtrail 0.6.3。下のボタンは x64 PC 用です。ARM64 には[インストーラー](https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-setup-arm64.exe)と[ポータブル版 zip](https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-windows-arm64.zip)があります。ARM64 版は ARM の実機ではテストされていません。

<table>
  <tr>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-setup-x64.exe"><img src="assets/readme/installer.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-setup-x64.exe">インストーラー</a></b><br>
      <sub>8.7 MB。スタートメニューと「送る」に Downtrail を追加します。設定 → バージョン情報 から更新できます。</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-windows-x64.zip"><img src="assets/readme/portable.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-windows-x64.zip">ポータブル zip</a></b><br>
      <sub>9.8 MB。インストール不要：展開して Downtrail.exe を実行します。USB メモリで使う場合は、同じ場所に <code>portable</code> という名前の空のファイルを置きます。</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://addons.mozilla.org/firefox/addon/downtrail/"><img src="assets/readme/browser-extension.svg" width="64" alt=""></a><br>
      <b><a href="https://addons.mozilla.org/firefox/addon/downtrail/">Firefox アドオン</a></b><br>
      <sub>Firefox Add-ons から入手できます。Chrome、Edge などの Chromium 系ブラウザーでは<a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/downtrail-extension-chrome-0.1.18.zip">拡張機能の zip</a>（<a href="#インストールパッケージ化せずに">インストール方法</a>）を使います。</sub>
    </td>
  </tr>
</table>

インストール済みの場合は、設定 → バージョン情報 → **今すぐ更新** で最新版が同じ場所にインストールされます。以前のバージョンとチェックサムは[リリースページ](https://github.com/smirsyad/downtrail/releases)にあります。

[Scoop](https://scoop.sh) を使う場合はポータブル版がインストールされ、`scoop update` で更新できます：

```sh
scoop bucket add downtrail https://github.com/smirsyad/scoop-bucket
scoop install downtrail
```

<p align="center"><a href="docs/video/downtrail-highlights.mp4"><img src="docs/video/preview.webp" alt="路線図のように描いた71秒の Downtrail 紹介：リンクの追加、最大32接続、一覧、キュー、動画の画質、ブラウザー拡張機能。チェックサムの確認とスマホからの操作も紹介し、最後はプロキシ、振り分けルール、履歴です。" width="800"></a></p>
<p align="center"><a href="docs/video/downtrail-highlights.mp4">音声付きで見る（MP4、71秒）</a></p>

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## ダウンロードをスマホで

<p align="center"><img src="assets/readme/remote.svg" width="800" alt="イラスト：PC とスマホに同じダウンロード一覧が表示され、暗号化された線でつながっています。"></p>

0.6.0 で登場した **Android 版 Downtrail** は、PC の Downtrail を操作するリモコンです。ファイルはスマホではなく PC に保存されます。

- **ライブで確認。** 速度、残り時間、各ファイルのパーツがそのまま表示されます。
- **手元で操作。** 離れた場所から一時停止、再開、再試行、削除ができます。スマホから削除してもファイルは消えません。
- **リンクを送信。** スマホのブラウザーやほかのアプリから共有すると、PC がダウンロードします。
- **終わったらお知らせ。** ダウンロードが完了または失敗すると通知します。PC の一時停止や、キューの開始と停止もできます。
- **PC を見つけ直す。** ルーターが PC に新しいアドレスを割り当てても、ペアリングし直さずにアプリが見つけます。クイック設定のタイルで PC を 1 時間停止できます。
- **家の中で完結。** QR コードでペアリングし、自分のネットワーク内で暗号化して通信します。アカウントもサーバーも不要です。PC 側でスマホを閲覧のみに設定することもできます。

<p align="center"><a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.2-android.apk"><b>Android APK を入手</b></a>（1.8 MB、Android 8 以降） · <a href="#android-app">3 ステップで設定</a></p>

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## 主な機能の紹介

<p align="center"><img src="assets/readme/journey.ja.svg" width="800" alt="ダウンロードがたどる駅：待機中、接続中、ダウンロード中、確認中、完了。"></p>

- **速い。** 1 ファイルあたり最大 32 本の接続。終わった接続は残りで最大の区間の半分を引き継ぐので、遊んでいる接続はありません。再起動後も、ネットワークが切れたあとも、ダウンロードは続きます。
- **動画。** HLS と DASH のストリームは追加なしでダウンロードできます。任意の動画パックで YouTube などの動画サイトにも対応し、画質とサイズが一覧に出て、プレイリストは一覧から選べます。
- **ブラウザー拡張機能。** Chrome、Edge、Firefox がページの Cookie と一緒にダウンロードを送り、ページが再生する動画とストリームを一覧にし、選択したテキスト内のリンクも送ります。
- **キューとスケジューラ。** キューはいくつでも作れて、それぞれに時間を設定できます。キューごと、ダウンロードごとの速度制限、決めた時間帯の制限、1 件だけの開始時刻にも対応します。
- **保存したものを確認。** サイトが公開しているチェックサムを見つけてファイルを検証します。任意で Microsoft Defender のスキャンと、SmartScreen が引き続き確認できる Mark of the Web も付けます。
- **ひと目でわかる。** リスト脇のラインが、各ダウンロードの状態を示します。確認や展開の処理中、再試行待ち、開始時刻までのカウントダウン、画面外で進行中などです。完了したものには所要時間と平均速度が表示され、短い音が出来事を知らせます（ダウンロードやキューの完了、失敗、安全でないおそれのあるファイルなど）。音はオフにできます。
- **リストを引き継ぐ。** aria2 や Motrix のセッションファイル、IDM のエクスポートファイル、Gopeed のデータベース、AB Download Manager からコピーした JSON、リンクを並べたテキストファイル、ブラウザーのダウンロード一覧から読み込めます。追加する項目を選ぶと、完了済みのファイルは完了として、それ以外は一時停止の状態で追加されます。
- **使い方に合わせる。** 振り分けルールで名前ごとにフォルダーへ保存でき、HTTP または SOCKS5 プロキシも使えます。削除したダウンロードは履歴から探してもう一度取得できます。まとめて追加したリンクは名前付きのグループとして 1 行にまとめられ、`ftps://` のリンクは暗号化された `ftp://` として使えます。
- **見失わない。** ダウンロード元のページのタイトルで検索でき、そのページを開き直せます。GitHub のリリースファイルは監視でき、新しいバージョンが出ると通知します。
- **スマホで操作。** Android 版 Downtrail は PC のダウンロードをライブで表示し、一時停止と再開ができ、自分のネットワーク経由でリンクを PC に送れます。

すべての機能は[機能](docs/features.ja.md)にまとめています。

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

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
    <td width="50%"><img src="docs/screenshots/settings.png" alt="検索ボックスのある設定画面。ページは左側に停車駅のように並び、「一般」ページが開いています。"></td>
  </tr>
  <tr>
    <td align="center">どれだけ、どこから、何を、いつダウンロードしたか</td>
    <td align="center">設定の各ページは左側の停車駅。検索でどの項目も見つかります</td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/screenshots/proxy.png" alt="ネットワーク設定。プロキシの選択は 1 本の線上の 3 つの駅（Windows と同じ、プロキシなし、手動）で、アドレス、任意のログイン情報、プロキシを通さないサイトを指定できる。"></td>
    <td width="50%"><img src="docs/screenshots/sorting-rules.png" alt="ルール設定。3 件の振り分けルールがあり、それぞれファイル名のパターンと保存先フォルダーを持つ。"></td>
  </tr>
  <tr>
    <td align="center">HTTP または SOCKS5 プロキシ。通さないサイトも指定できます</td>
    <td align="center">振り分けルールで名前ごとにフォルダーへ保存</td>
  </tr>
  <tr>
    <td colspan="2"><img src="docs/screenshots/history.png" alt="履歴ウィンドウ。削除したダウンロードがサイト、削除日、サイズとともに並び、それぞれにもう一度ダウンロードするボタンがある。"></td>
  </tr>
  <tr>
    <td colspan="2" align="center">削除したものを履歴から探して、もう一度ダウンロード</td>
  </tr>
  <tr>
    <td colspan="2"><img src="docs/screenshots/main-light.png" alt="ライトテーマ Daylight のメイン画面。3 件のダウンロードが進行中で、詳細パネルが開いている。"></td>
  </tr>
  <tr>
    <td colspan="2" align="center">ライトとダークの 8 テーマ（画像は Daylight）</td>
  </tr>
</table>

<p align="center"><img src="assets/readme/themes.svg" width="800" alt="8 つのテーマ：Graphite、Midnight、Abyss、Ember、Daylight、Paper、Frost、High contrast。"></p>

<p align="center"><a href="docs/video/downtrail-rebrand.mp4"><img src="docs/video/rebrand-preview.webp" alt="ByteRush から Downtrail へ。新しい名前、新しいアイコン、路線図風のデザインを、変更前と変更後で紹介します。" width="800"></a></p>
<p align="center"><a href="docs/video/downtrail-rebrand.mp4">名前とデザインの刷新、音声あり（MP4、48秒）</a></p>

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

<a id="android-app"></a>

## Android アプリ

Android 版 Downtrail は、PC のダウンロードを表示して操作します。スマホには何もダウンロードしません。

1. スマホで [APK](https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.2-android.apk) を入手して開きます。ブラウザーからのインストールを許可するよう Android が確認します。Android 8 以降が必要です。
2. PC で **設定 → ブラウザー連携 → スマホから操作** をオンにし、**スマホをペアリング** を選びます。Windows ファイアウォールに聞かれたら、プライベートネットワークで Downtrail を許可します。
3. アプリで QR コードを読み取ります。スマホは PC と同じネットワークに接続してください。

スマホはペアリングした PC とだけ、暗号化した接続で直接通信します。間にサーバーはありません。受け取る情報は[プライバシーポリシー](https://smirsyad.github.io/downtrail/privacy-policy.html)（英語）に記載しています。

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

<a id="browser-extension"></a>

## ブラウザー拡張機能

[extension/](extension) フォルダーには、Chrome、Edge、Brave、Opera などの Chromium 系ブラウザー向けの Manifest V3 拡張機能があります。Firefox（140 以降）では、Service Worker の代わりにバックグラウンドスクリプトを使うパッケージを使います（後述）。

### インストール（パッケージ化せずに）

**Chrome / Edge / Brave**
1. `chrome://extensions`（または `edge://extensions`）を開きます。
2. **デベロッパーモード** をオンにします。
3. **パッケージ化されていない拡張機能を読み込む** をクリックし、フォルダーを選びます。先にリリースの[拡張機能の zip](https://github.com/smirsyad/downtrail/releases/download/v0.6.3/downtrail-extension-chrome-0.1.18.zip) を展開するか、リポジトリの `extension` フォルダーを使います。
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

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## アプリの使い方

- **追加**：`Ctrl+N`、**追加** ボタン、ウィンドウ内のどこかにリンクを貼り付ける（`Ctrl+V`）、またはリンクやリンクファイルをドロップ
- **ダイアログから開始**：`Ctrl+Enter`
- **検索**：`Ctrl+F`
- **選択**：クリック、`Ctrl`+クリック、`Shift`+クリック、`Ctrl+A`。矢印キー、`Home`、`End`、`PgUp`、`PgDn` で移動、`Shift` + 矢印キーで範囲を広げる
- **Enter** または **ダブルクリック** で完了したファイルを開く（実行中なら一時停止 / 再開）、**Space** で選択項目を一時停止 / 再開、**Ctrl+C** でリンクをコピー
- **Delete** で選択項目を一覧から削除（ファイルは残る）、**Shift+Delete** でファイルも削除、**Ctrl+Z** で直前に削除した項目を元に戻す
- **Ctrl+Enter** で選択したファイルをフォルダーに表示
- **Ctrl+K** でコマンドパレット、**Ctrl+D** で詳細パネルの表示 / 非表示、**Ctrl+Q** でキュー、**Ctrl+,** で設定。**Ctrl +**、**Ctrl −**、**Ctrl 0** で表示サイズを変更
- 行をサイドバーのキューに **ドラッグ** すると移動できます。完了したファイルをウィンドウの外へドラッグすると、エクスプローラーや他のアプリに渡せます
- 行を **右クリック** すると、開く、フォルダーで表示、ログを表示、再開、一時停止、リンクを更新、再ダウンロード、キューへ移動、速度制限、リンクをコピー、ファイルを再検証、チェックサムをコピー、削除
- **F1**（または `?`）ですべてのショートカットを表示

コマンドラインやスクリプトから：

```sh
Downtrail.exe --add https://example.com/file.zip      # リンク 1 つ（--add を繰り返すと複数）
Downtrail.exe links.txt                               # テキストファイルや .url ショートカット内のすべてのリンク
curl -X POST http://127.0.0.1:15160/add -d '{"url":"https://example.com/file.zip"}'
Downtrail.exe https://example.com/file.zip --start --folder D:\Backups --name nightly.zip
Downtrail.exe --pause-all                             # または --resume-all
```

リンクに指定できるオプション：`--folder`、`--name`、`--queue`、`--connections`（1～32）、`--checksum`、`--start`。**設定 → 連携 → コマンドラインからの確認なしのダウンロード開始を許可** をオンにすると、`--start` は「新規ダウンロード」を開かずに開始します。誤ったオプションは終了コード 2 になります。

Downtrail が起動中ならリンクはそちらに送られ、起動していなければ「新しいダウンロード」ダイアログにリンクを入れた状態で起動します。インストーラーはエクスプローラーの **送る** メニューにも Downtrail を追加します（`.url` ショートカットやリンク一覧を選択 → 送る → Downtrail）。

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## もっと見る

- [機能](docs/features.ja.md)：Downtrail ができることを分野別にすべて掲載
- [開発](docs/development.ja.md)：ソースからのビルド、インストーラー、コードの構成、拡張機能のパッケージ化、パフォーマンスの数値、言語の追加、ブランド
- [デザインガイドライン（PDF、英語）](docs/Downtrail-design-guideline.pdf)：案内サインの考え方、アイコン、色、書体、動き

Downtrail は Rust で書かれています。機能は [AB Download Manager](https://github.com/amir1376/ab-download-manager) を参考にし、デザインは独自です。UI は **egui/eframe**、通信は **tokio** + **reqwest**（rustls による TLS）で作られています。

バージョン 0.3.0 までは **ByteRush** という名前でした。更新してもダウンロード一覧と設定はそのまま引き継がれます。

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## ライセンス

[MIT](LICENSE)
