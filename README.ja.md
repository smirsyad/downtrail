<p align="center"><a href="README.md">English</a> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.es.md">Español</a> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <a href="README.zh-CN.md">简体中文</a> · <b>日本語</b></p>

<p align="center"><img src="assets/icon-256.png" width="112" alt="Downtrail のロゴ"></p>

<h1 align="center">Downtrail</h1>
<p align="center">アニメーションするインターフェースと連携ブラウザー拡張機能を備えた、高速なマルチ接続ダウンロードマネージャー（デスクトップ向け）。</p>

Downtrail は Rust で書かれています。機能は [AB Download Manager](https://github.com/amir1376/ab-download-manager) を参考にし、デザインは独自です。UI は **egui/eframe**、通信は **tokio** + **reqwest**（rustls による TLS）で作られています。

バージョン 0.3.0 までは **ByteRush** という名前でした。更新してもダウンロード一覧と設定はそのまま引き継がれます。

## ダウンロード

Windows 10 / 11（x64）向け Downtrail 0.4.0。

<table>
  <tr>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/Downtrail-0.4.0-setup-x64.exe"><img src="assets/readme/installer.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/Downtrail-0.4.0-setup-x64.exe">インストーラー</a></b><br>
      <sub>7.8 MB。スタートメニューと「送る」に Downtrail を追加します。設定 → バージョン情報 から更新できます。</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/Downtrail-0.4.0-windows-x64.zip"><img src="assets/readme/portable.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/Downtrail-0.4.0-windows-x64.zip">ポータブル zip</a></b><br>
      <sub>8.2 MB。インストール不要：展開して Downtrail.exe を実行します。USB メモリで使う場合は、同じ場所に <code>portable</code> という名前の空のファイルを置きます。</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://addons.mozilla.org/firefox/addon/downtrail/"><img src="assets/readme/browser-extension.svg" width="64" alt=""></a><br>
      <b><a href="https://addons.mozilla.org/firefox/addon/downtrail/">Firefox アドオン</a></b><br>
      <sub>Firefox Add-ons から入手できます。Chrome、Edge などの Chromium 系ブラウザーでは<a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/downtrail-extension-chrome-0.1.10.zip">拡張機能の zip</a>（<a href="#install-unpacked">インストール方法</a>）を使います。</sub>
    </td>
  </tr>
</table>

インストール済みの場合は、設定 → バージョン情報 → **今すぐ更新** で最新版が同じ場所にインストールされます。以前のバージョンとチェックサムは[リリースページ](https://github.com/smirsyad/downtrail/releases)にあります。

## 主な機能の紹介

<p align="center"><a href="docs/video/downtrail-highlights.mp4"><img src="docs/video/preview.webp" alt="60 秒の Downtrail 紹介：1 ファイルを複数接続で取得、1 接続と 8 接続の比較、接続の詳細パネル、今すぐまたは時刻指定での開始、キューとスケジューラー、テーマの切り替え、ダウンロード使用量、CPU とメモリの使用量。動画内の文字は英語です。" width="800"></a></p>
<p align="center"><a href="docs/video/downtrail-highlights.mp4">音声付きで見る（MP4、60 秒）</a></p>

## スクリーンショット

<p align="center"><img src="docs/screenshots/main-dark.png" alt="ダークテーマ Graphite の Downtrail メイン画面：3 件のダウンロードがそれぞれ約 7.8 MB/s で進行中。一覧には失敗・一時停止・キュー待ち・完了のダウンロード、サイドバーにはライブラリ、カテゴリ、タグ、保存したビュー、使用量カード、詳細パネルには速度グラフと 8 本の接続が表示されている。" width="100%"></p>

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/new-download.png" alt="「新しいダウンロード」ダイアログ：確認済みのリンク（3.19 GB、再開可能、マルチ接続）と、完了時の動作、ファイル名、任意のチェックサム、保存先、接続数、キューの選択。"></td>
    <td width="50%"><img src="docs/screenshots/context-menu.png" alt="完了したダウンロードの右クリックメニュー。各項目にアイコンとショートカットキーが付いている。"></td>
  </tr>
  <tr>
    <td align="center">開始前にリンクを確認。完了したときの動作も選べます</td>
    <td align="center">右クリックですべての操作。タグやダウンロードごとの速度制限も</td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/screenshots/usage.png" alt="過去 30 日間のダウンロード量：合計、1 日平均、日ごとの棒グラフ、平均速度付きのよく使うサイト、ファイルの種類、多い時間帯。"></td>
    <td width="50%"><img src="docs/screenshots/settings.png" alt="全般、ネットワーク、外観、連携、ルール、バージョン情報のタブがある設定画面。全般タブは見出しで区切られている。アプリ（言語、ウィンドウを閉じたときの動作、Windows と同時に起動、コピーしたリンク）、続いてファイルの保存。"></td>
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

## ブランド

ロゴは、スピードラインを引きながら勢いよく落ちてトレイに着地するダウンロード矢印で、紫 → 青 → シアンのグラデーション（`#8B5CFF → #5B7CFF → #17C3F2`）です。

- ソース：[assets/icon.svg](assets/icon.svg)
- アプリ内では、待機中はアイコンの画像を表示し、ダウンロード中はラインが下へ流れるベクター描画（[src/ui/widgets.rs](src/ui/widgets.rs) `paint_logo`）に切り替わります。ダウンロード中はロゴと文字ロゴの背後に「ワープ」する星空が流れます。星は矢印から飛び出し、速度が上がるほど速く、接続が増えるほど数が増えます。
- 文字ロゴは、テキスト色の「Down」とアクセント色の「trail」で構成され、設定で選んだアクセント色に合わせて変わります。ブランドのグラデーションはロゴだけに使われます。
- それ以外の画面は落ち着いた見た目です。サイドバーのアイコンは単色（選択中の項目だけアクセント色）で、色は進捗、動作中を示す点、状態バッジなど状態の表示に使われます。
- 既定のアクセント色は「Downtrail」インディゴ（`#6270FF`）です。

SVG を編集したあと、すべてのアイコン（ウィンドウ、`.exe`、拡張機能）を作り直すには：

```sh
cargo run --example gen_icons --features icons
```

## 機能

| 分野 | 内容 |
|---|---|
| **ダウンロード** | |
| マルチ接続ダウンロード | ファイルを最大 32 個に分割し、別々の HTTP/1.1 接続で並行してダウンロードします（HTTP/2 では 1 本にまとめられてしまうため）。各部分はあらかじめサイズを確保したスパースファイルの該当位置へ直接書き込まれるので、大きなファイルでもディスクを待たずに始まります |
| 動的な分割 | ある接続が終わると、残っている最大の部分の半分を引き受けるため、終盤に遊んでいる接続が出ません |
| 制限への対応 | `429`/`503` を受けると、失敗させずに接続数を減らします。拒否された部分は空いた接続が引き継ぎます |
| 一時停止 / 再開 | 進捗は部分ごとに保存され、アプリを再起動しても各部分は止まった位置から再開します。その間にサーバー上のファイルが変わっていた場合は、2 つの版を混ぜずに最初からダウンロードし直します |
| 再試行 | 接続ごとに指数的に間隔を空けて再試行します。進み続けている接続は再試行回数がリセットされます |
| 回線復帰で再開 | 回線が切れて止まったダウンロードは、回線が戻ると自動で再開します（既定でオン） |
| 失敗したダウンロードの再試行 | サーバーエラー（5xx、レート制限）で止まったダウンロードを 2、5、10 分後に最大 3 回再試行します。再起動をまたいでも有効です（既定でオン）。一覧に再試行の時刻が表示され、ステータスバーに件数が出ます |
| ディスク容量の保護 | ドライブの空きが残り 300 MB になると、途中で失敗させずに通知して一時停止します |
| 従量制接続とバッテリー | 設定 → 全般：そのまま続ける、1 MB/s に落とす、または一時停止。定額の Wi-Fi に戻るか電源につなぐと再開します。適用中はステータスバーに表示されます |
| PC をスリープさせない | ダウンロード中は Windows が自動でスリープしません。画面は通常どおり消えます（設定 → 全般、既定でオン） |
| 範囲指定に非対応のサーバー | 自動で検出し、1 本の接続でダウンロードします |
| FTP | `ftp://` リンク（匿名、またはリンク内のログイン情報付き）：まずサイズと再開の可否を確認し、サーバーが許せば複数の接続で取得します |
| ブラウザーのセッション | 拡張機能から送られたダウンロードは、ページの Cookie、リファラー、ユーザーエージェントを使います。サーバーがこれらのヘッダーを拒否した場合は Cookie だけで再試行します |
| **コントロール** | |
| 速度制限 | 全体の制限（ステータスバーの速度をクリック、または 設定 → ネットワーク）、時間帯と曜日ごとの制限（作業中など。設定 → ネットワーク）、実行中のダウンロードで分け合うキューごとの制限（キュー。適用中はステータスバーに表示）、ダウンロードごとの制限（右クリック → 速度制限） |
| キューとスケジューラー | キューはいくつでも作成でき、それぞれ「同時ダウンロード数」、開始・停止時刻、曜日を設定できます |
| 時刻を指定して開始 | 1 件のダウンロードを指定の時刻まで待たせられます（新規ダウンロード → 時刻を指定）。PC の電源が切れている間に過ぎた時刻の分は、次の起動時に開始します |
| 失敗したあと | ステータスバーまたは Ctrl+K から、失敗したダウンロードをまとめて再試行します |
| プログラムから開く… | 完了したファイルを右クリックすると、Windows の選択画面から別のプログラムで開けます |
| すべて完了したら | トレイのメニュー：何もしない、スリープ、またはシャットダウン |
| 既存のファイル | 両方を残す（新しい方の名前を変更）か置き換えるか。「新しいダウンロード」でダウンロードごとに選べ、既定値は 設定 → 全般 にあります |
| サイトのルールとログイン | 設定 → ルール：サイトごとの保存先、接続数、速度制限、キューを設定し、「新しいダウンロード」で使われます（ルールが適用されるとその旨が表示されます）。ルールには、ログインが必要なサイトや FTP サーバーのログイン情報を保存できます。パスワードは Windows 資格情報マネージャーに保存され、そのサイトにだけ送られます |
| 削除 | 「ファイルごと削除」はファイルをごみ箱に移します（設定 → 全般 で完全に削除するようにもできます）。一覧からの削除は元に戻せます |
| チェックサム | Downtrail はダウンロード元が公開しているチェックサム（サーバーのヘッダー、ダウンロードの隣にある `SHA256SUMS` 形式のファイル、GitHub の各アセットの SHA-256、ダウンロードページでリンクの横に表示されたハッシュ。最後のものは拡張機能が読み取ります）を見つけるか、貼り付けたものを受け取り、完了したファイルを検証します。結果と出どころは一覧、詳細パネル、通知に表示され、一致しない場合は再ダウンロードまたはファイルの削除を選べます。右クリックで再検証やチェックサムのコピーもできます。設定 → 全般 で切り替え可能 |
| ウイルススキャン | 任意：Microsoft Defender が完了した各ファイルをスキャンし、脅威が見つかると Downtrail が知らせます。スキャンはお使いの PC 上で行われます |
| Mark of the Web | 完了したファイルには、ブラウザーと同じようにインターネットから来たことを示す印が付き、実行や表示の前に SmartScreen や Office の保護ビューが確認します。印の付いたアーカイブから展開したファイルにも付きます |
| アーカイブの展開 | 任意（設定 → 全般）：完了した `.zip`、`.7z`、`.rar`、`.tar`、`.tar.gz` を同じ名前のフォルダーに展開し、必要なら元のファイルを削除します。チェックサムが一致しないアーカイブは展開されず、新しいフォルダーの外には何も書き込まれません |
| **ダウンロードの追加** | |
| 事前の情報取得 | 「新しいダウンロード」は開始前にファイル名、サイズ、再開の可否を取得し、重複を警告します |
| まとめて追加 | 複数のリンクを一度に貼り付ける、リンクやリンクファイルをウィンドウにドロップする、または他のアプリでコピーしたリンクを Downtrail に提案させることができます。複数のリンクは、各ファイルのサイズ、絞り込みボックス、種類別フィルターを備えたチェック付きの一覧で表示され、すでにあるリンクには「追加済み」と表示されます |
| 範囲指定のリンク | `photo[001-120].jpg`（または `[a-z]`）は範囲内のすべてのリンクに展開され、ダイアログに件数が表示されます（一度に最大 1,000 件） |
| 名前のテンプレート | 設定 → 全般：自分で名前を付けなかったダウンロードに `{name}`、`{ext}`、`{date}`、`{site}`、`{n}` から名前を付けます。ダイアログでプレビューできます |
| 完了したら | ダウンロードごとに、開く、フォルダーで表示する、自分のコマンドを実行する（`{file}`、`{folder}`、`{name}`。設定でコマンドを許可した場合のみ）を選べます |
| コマンドラインと「送る」 | `Downtrail.exe --add <リンク>`、リンク一覧や `.url` ショートカット、エクスプローラーの **送る → Downtrail**（[アプリの使い方](#using-the-app)を参照） |
| カテゴリ | 圧縮ファイル、ドキュメント、音楽、プログラム、動画、画像、その他。必要に応じて種類ごとにダウンロードフォルダー内のサブフォルダーへ保存でき、フォルダー名も変更できます（設定 → 全般） |
| **動画** | |
| ストリーム（HLS・DASH） | `.m3u8` や `.mpd` のプレイリストのリンクは、Downtrail 自身が専用の接続、速度制限、一時停止と再開でダウンロードします。画質を選ぶと、断片が複数同時に取得され、順番に書き込まれます。暗号化（AES-128）と fMP4 のストリームにも対応します。HLS の断片は 1 つの `.ts` ファイルになり、別トラックの音声は動画パックの ffmpeg が結合します。ライブ配信や保護された（DRM）ストリームは、分かりやすい言葉で拒否されます。追加の準備は不要で、ブラウザー拡張機能はポップアップにページのストリームを一覧表示します |
| 動画サイト（動画パック） | 任意で、初期状態ではオフです（設定 → 動画）。オンにすると取得するものが表示され、そのあと [yt-dlp](https://github.com/yt-dlp/yt-dlp)、LGPL ビルドの [ffmpeg](https://github.com/BtbN/FFmpeg-Builds)、[Deno](https://github.com/denoland/deno)（合計約 150 MB）をダウンロードし、それぞれリリースが公開する SHA-256 で確認します。PC にすでにあるプログラムを使うこともできます。YouTube や Vimeo などの動画ページのリンクを貼ると、新規ダウンロードにタイトル、長さ、サイズ付きの画質一覧が表示され（MP4 を優先）、動画は進行状況、一時停止、再開、キュー、スケジューラー、速度制限、「完了したら」を備えた通常の行になります。プレイリストとチャンネルはチェックボックス付きの一覧で開き、200 本ずつ、**さらに 200 本を読み込む** で続きを取得します。パックがオフのときは何もダウンロードされず、動画サイトのリンクには一行の控えめな案内だけが出ます。プログラムは単独で、コンソールウィンドウなしで動き、Downtrail の終了とともに止まります。パックをオフにしてもプログラムは残り、**取得したプログラムを削除** を選ぶと消えます |
| 制限 | DRM で保護されたサービス（Netflix、Disney+、Spotify など）はダウンロードできず、ライブ配信には対応していません。サイトの利用規約とお住まいの地域の法律を守ってください |
| **普段の使い勝手** | |
| 一覧 | 追加日順に並び、今日、昨日、今週、それ以前にまとめられます（見出しをクリックで折りたたみ）。完了したファイルには Windows のアイコンが表示され、検索結果はハイライトされます。複数行を選ぶと、合計サイズと一括操作のバーが現れます |
| 使用量ページ | サイドバー下部の使用量カードをクリックするか Ctrl+K で探します：過去 7 日・30 日・12 か月のダウンロード量、よく使うサイト（平均速度付き）、ファイルの種類、多い時間帯。集計はお使いの PC 上だけで行われます |
| 詳細パネル | 選択したダウンロードの詳細を一覧の下に表示します（`Ctrl+D` で表示・非表示、端をドラッグして高さを変更）。状態の横にサイズと進捗または完了時刻が並びます。**情報**（最高速度付きの速度グラフ、サイズ、残り時間または完了時刻、接続マップ）、**接続**（各部分の範囲、進捗、状態）、**ログ**（再試行、速度制限、チェックサムやスキャンの結果などの経過。未完了のダウンロードは再起動後も直近 50 行を保持）。長いリンクやパスは中央を省略し、ファイル名が見えるようにします。失敗の通知と右クリックメニューには **ログを表示** があります |
| サイドバー | ライブラリ、カテゴリ、キューと、それぞれの件数（0 件は薄く表示）。タグと保存したビューには専用の欄があります。キューは状態を表示し（「実行中 · 2/3」「02:00 に開始」、制限）、ダウンロードをドラッグすると移動でき、**+** で新しいキューを作れます。*ダウンロード中* の周りのリングは全体の進捗に合わせて埋まります。矢印キーで移動し、`Enter` で開きます |
| 上部バー | 追加、再開 / 一時停止 / 削除（未選択時は **すべて再開** と **すべて一時停止**）、現在のキュー名、件数表示付きの検索（「3 / 120」）、絞り込み、詳細パネルの切り替え、キュー（`Ctrl+Q`）、設定 |
| タグ | 右クリックメニューからダウンロードにタグ（「仕事」「講座」）を付けられます。タグはサイドバーと詳細パネルに表示され、検索でも見つかります（`#仕事` はタグだけを検索） |
| 絞り込みとビュー | 検索欄の横の漏斗アイコンで、サイズ、追加日、サイトで絞り込めます。サイドバーや検索と組み合わせられ、**ビューを保存** でその組み合わせに名前を付けてサイドバーに残せます |
| コマンドパレット | **Ctrl+K**：コマンド、場所（キュー、カテゴリ、タグ、ビュー）、テーマ、ファイル名の一部を入力して Enter |
| ステータスバー | 合計速度と制限（クリックで変更。時間指定の制限は終了時刻を表示）、実行中・待機中・完了の件数（クリックで一覧を絞り込み）、残り時間、次に予定されているキュー、ディスクの空き容量（クリックでフォルダーを開く）、ブラウザー連携の状態 |
| エクスポートとインポート | 設定 → 全般：ダウンロード一覧、キュー、設定を 1 つのファイルにまとめ、バックアップや別の PC への移行に使えます |
| テーマ | 8 つのテーマ（Graphite、Midnight、Abyss、Ember、Daylight、Paper、Frost、ハイコントラスト）と *システムに合わせる*、6 色のアクセント色。切り替えると画面全体がなめらかに変わります。`Ctrl +` / `Ctrl −` で表示サイズを変更 |
| 言語 | English、Bahasa Indonesia、Español、Deutsch、Français、简体中文、日本語。既定ではシステムの言語に従います |
| システムトレイ | ウィンドウを閉じるとき、トレイに最小化する（ダウンロードは続き、ブラウザーからのリンクも届く）か終了するかを一度だけ尋ねます。選択は記憶され、設定 → 全般 で変更できます。トレイのメニューには、すべて一時停止 / 再開、最近のダウンロード、*すべて完了したら* があり、タスクバーのボタンには全体の進捗と実行中の件数が表示されます。そのプレビューには **すべて一時停止** / **すべて再開** ボタンがあり、右クリックで「新しいダウンロード」「コピーしたリンクをダウンロード」「ダウンロードフォルダーを開く」を選べます |
| Windows と同時に起動 | 任意（設定 → 全般）：サインイン時に Downtrail を起動し、既定ではそのままトレイに入ります（*最小化して起動*）。ユーザーごとの Run エントリーを使うので、タスクマネージャーのスタートアップアプリにも表示され、そこで無効にした設定も尊重されます |
| スクリーンリーダー | 一覧、ツールバー、サイドバー、ステータスバー、詳細パネル、ダイアログ、設定はナレーターと NVDA 向けに名前と状態を持ち、通知は表示時に読み上げられます |
| ポータブルモード | `Downtrail.exe` の隣に `portable` という名前の空のファイルを置くと、すべてのデータが隣の `data` フォルダーに保存されます（USB メモリ向け） |
| 更新 | 設定 → バージョン情報 で GitHub に新しいリリースがあるかを知らせます（起動時と 1 日 1 回、オフにも可能）。**今すぐ更新** はインストーラーをダウンロードして検証し、インストールして Downtrail を再起動します。**変更履歴** でリリースノートを表示します |
| コンパクトなタイトルバー | 初期設定でオン：OS のタイトルバーをアプリ独自のバーに置き換えます。最小化 / 最大化 / 閉じる、ドラッグで移動、ダブルクリックで最大化、端でサイズ変更ができます |

アニメーションは原因と結果を示すためにあります。ダウンロード中はロゴの背後に星が流れ、ダイアログはクリックした位置から広がり、カードが **ダウンロード** ボタンから新しい行へ飛び、削除した行はごみ箱へ飛び込み、再生と一時停止は互いに形を変え、チェックサムの結果はスタンプのように現れ、最高速度を更新すると「新記録」がきらめき、アイコンはポインターやクリックに軽く反応します。すべてのアニメーションは [src/ui/anim.rs](src/ui/anim.rs) を通るので、**設定 → 外観 → アニメーションの速さ / 動きを減らす** でまとめて調整できます。Windows のアニメーション効果がオフのときは、動きを減らすが自動でオンになります。

<a id="browser-extension"></a>
## ブラウザー拡張機能

[extension/](extension) フォルダーには、Chrome、Edge、Brave、Opera などの Chromium 系ブラウザー向けの Manifest V3 拡張機能があります。Firefox（140 以降）では、Service Worker の代わりにバックグラウンドスクリプトを使うパッケージを使います（後述）。

できること：

- **ダウンロードの引き継ぎ。** 一覧にある種類（zip、exe、mp4、pdf…）のリンク、または 25 MB を超えるファイルのリンクをクリックすると、ブラウザーのダウンロードを取り消し、ページの Cookie とともに Downtrail の *新しいダウンロード* ダイアログで開きます。アプリが起動していなければ、ブラウザーが通常どおりダウンロードします。
- **右クリックメニュー。** *Downtrail でリンクをダウンロード*、*Downtrail でメディアをダウンロード*（画像、動画、音声）、*このページのすべてのリンクをダウンロード…*
- **ポップアップ。** 接続状態、引き継ぎのオン / オフ、リンクを送る入力欄、現在のページのダウンロード可能なリンクをすべて送るボタンがあります。
- **このページの動画とストリーム。** ページで再生されている動画ファイル（埋め込みプレーヤー内も含む）と、ページが分割して読み込むストリーム（HLS・DASH）を一覧にし、それぞれにダウンロードボタンを付けます。ストリームは Downtrail 自身が取得します。動画パックがオンのときは、**このページの動画を送る** でページのリンクを送り、Downtrail に動画を探させます。Chromium 系ブラウザーでは YouTube でこのボタンを隠し、Firefox では表示します。
- **選択範囲のリンク。** リンクを含む文字列を選択して右クリックし、*選択範囲のリンクをダウンロード* を選びます。
- **ページ上のチェックサム。** リンク 1 つ、またはページ上のすべてのリンクを送るとき、各リンクの横やファイル名を含む行に表示されたチェックサムをページから探し、そのハッシュだけを渡して、Downtrail が完了したファイルを検証できるようにします。どのハッシュがどのファイルのものか判断できない場合（横に複数ある、2 つのリンクで共有されているなど）、そのファイルにはチェックサムを付けません。
- **オプションページ。** アプリのポート、ファイルの種類、サイズのしきい値、除外するサイト、Cookie の共有を設定できます。

<a id="install-unpacked"></a>
### インストール（パッケージ化せずに）

**Chrome / Edge / Brave**
1. `chrome://extensions`（または `edge://extensions`）を開きます。
2. **デベロッパーモード** をオンにします。
3. **パッケージ化されていない拡張機能を読み込む** をクリックし、フォルダーを選びます。先にリリースの[拡張機能の zip](https://github.com/smirsyad/downtrail/releases/download/v0.4.0/downtrail-extension-chrome-0.1.10.zip) を展開するか、リポジトリの `extension` フォルダーを使います。
4. Downtrail のアイコンをツールバーに固定します。

**Firefox**

[Firefox Add-ons](https://addons.mozilla.org/firefox/addon/downtrail/) からインストールしてください。ソースからビルドしたものを試す場合：
1. `about:debugging#/runtime/this-firefox` を開きます。
2. `scripts\package-extension.ps1` を実行し（[パッケージ化](#packaging-for-the-stores)を参照）、**Load Temporary Add-on…** をクリックして `dist\downtrail-extension-firefox-<バージョン>.zip` を選びます。
3. サイトへのアクセス許可を求められたら許可してください。拡張機能がアプリにつながり、Cookie を読めるようになります。

拡張機能は `http://127.0.0.1:15160` でアプリと通信します。アプリでポートを変更した場合（設定 → 連携）は、拡張機能のオプションでも変更してください。

<a id="packaging-for-the-stores"></a>
### ストア向けのパッケージ化

```powershell
powershell -ExecutionPolicy Bypass -File scripts\package-extension.ps1
```

`dist\` に、それぞれのストアが求める manifest を持つ 2 つの zip が作られます。

| ファイル | アップロード先 | manifest の違い |
|---|---|---|
| `downtrail-extension-chrome-<バージョン>.zip` | Chrome ウェブストア、Microsoft Edge アドオン | `background.service_worker` のみ。Firefox 用のキーは削除 |
| `downtrail-extension-firefox-<バージョン>.zip` | addons.mozilla.org | `background.scripts`、アドオン ID、`data_collection_permissions: none` |

アップロードのたびに `extension/manifest.json` の `version` を上げてください。ストアは一度受け付けたバージョンを拒否します。

### ストアの掲載情報

[store/](store) には申請に必要なものがすべてあります：[掲載文、権限の説明、データ利用に関する回答](store/listing.md)、[プライバシーポリシー](store/privacy-policy.md)（公開用の [HTML 版](store/privacy-policy.html) も）、`store/assets` の画像（1280×800 のスクリーンショット 5 枚、440×280 と 1400×560 のプロモーション画像、ストア用アイコン）。画像は `store/src/*.html` から `scripts\render-store-assets.ps1` で生成します。

### プライバシー

- リンクと Cookie は、お使いのコンピューター上のアプリ（`127.0.0.1`）にだけ送られます。
- Cookie はリンクを 1 つ送るときだけ、そのリンクのサイトの分だけ送られ、オプションでオフにできます。
- ページからは、送るリンクのチェックサムだけが渡され、ページの本文が送られることはありません。
- ダウンロードが完了すると、アプリは保存データからそのダウンロードの Cookie を削除します。
- アプリで確認しない限り、何もダウンロードされません。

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
- **差分更新の行：** 一覧は表示行をキャッシュし、実行中または変化したダウンロードだけを読み直します（[src/ui/rows.rs](src/ui/rows.rs)）。アプリ全体の変更カウンターが「何も変わっていない」ことを知らせるので、長い履歴でもフレームごとの負担はありません。絞り込み、並べ替え、サイドバーの件数は、関係するものが変わったときだけ計算し直し、アニメーションは画面上の行だけに行います。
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

UI のテキストは [locales/](locales) にあり、言語ごとに 1 つの JSON ファイルで、ビルド時に埋め込まれます。言語を追加するには：

1. `locales/en.json` を `locales/<コード>.json` にコピーし、値を翻訳します。`{プレースホルダー}` はすべて残してください。
2. [src/i18n.rs](src/i18n.rs) の `Language` に項目を追加します（`ALL`、`native_name`、`source`、`detect`）。
3. `cargo test` を実行します。キーの不足、余分、空、または英語と異なるプレースホルダーがあるとテストが失敗します。

中国語と日本語では Windows 標準のフォント（Microsoft YaHei、Yu Gothic）を予備として使うため、これらの文字を含むファイル名はどの表示言語でも正しく表示されます。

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

## ビルド

```sh
cargo run --release
cargo test
```

既定の MSVC ツールチェーン（Visual Studio Build Tools をインストール済み）なら追加の設定は不要です。`x86_64-pc-windows-gnu` ツールチェーンでは、MinGW-w64 をインストールし（例：`winget install BrechtSanders.WinLibs.POSIX.MSVCRT`）、[.cargo/config.example.toml](.cargo/config.example.toml) を `.cargo/config.toml` にコピーしてパスを記入してください。

アプリのデータ（ダウンロード一覧、キュー、設定）は `%APPDATA%\Downtrail\Downtrail\data\state.json`（ポータブルモードでは exe の隣の `data\`）に保存されます。ダウンロード中は 15 秒ごとに隣の小さな `progress.json` に進捗を書き込むので、毎回履歴全体を書き直すことはありません。

### インストーラー

```powershell
winget install JRSoftware.InnoSetup   # 最初に一度だけ。Inno Setup 6.7 以降が必要
scripts\build-installer.ps1           # リリース版 exe をビルドし、dist\Downtrail-<バージョン>-setup-x64.exe を作成
```

インストーラー（[installer/downtrail.iss](installer/downtrail.iss)）は：

- 管理者権限を求めずに現在のユーザー向けにインストールします（`%LOCALAPPDATA%\Programs\Downtrail`）。選べば全ユーザー向けに Program Files へインストールすることもできます。
- アプリの通知 ID を持つスタートメニューのショートカット（必要ならデスクトップにも）を作成し、Windows の通知とタスクバーのグループ化が正しく働くようにします。
- 7 言語に対応し、Windows のライト / ダークモードに従います。
- 更新やアンインストールの前に、起動中の Downtrail に保存して終了するよう求めます。
- アンインストール時に、ダウンロード一覧と設定も削除するかを尋ねます（ダウンロードしたファイルには一切触れません）。

サイレントインストール：`Downtrail-<バージョン>-setup-x64.exe /VERYSILENT /CURRENTUSER`。インストーラーとポータブル zip には [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt) が含まれます（設定 → バージョン情報 から開けます）。依存関係が変わったら `python scripts/gen-third-party-licenses.py` で作り直してください。インストーラーのウィザード画像は `scripts\render-installer-art.ps1` がロゴから生成します。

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

## ライセンス

[MIT](LICENSE)
