<p align="center"><a href="README.md">English</a> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.es.md">Español</a> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <b>简体中文</b> · <a href="README.ja.md">日本語</a></p>

<p align="center"><img src="assets/icon-256.png" width="112" alt="Downtrail 标志"></p>

<h1 align="center">Downtrail</h1>
<p align="center">一款快速的多连接桌面下载管理器，拥有动画界面和配套的浏览器扩展。</p>

Downtrail 使用 Rust 编写。功能参考了 [AB Download Manager](https://github.com/amir1376/ab-download-manager)，界面为独立设计。界面基于 **egui/eframe**，网络部分使用 **tokio** + **reqwest**（rustls TLS）。

在 0.3.0 版本之前，Downtrail 名为 **ByteRush**；更新后下载列表和设置都会保留。

## 下载

适用于 Windows 10 和 11（x64）的 Downtrail 0.4.0。

<table>
  <tr>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/Downtrail-0.4.0-setup-x64.exe"><img src="assets/readme/installer.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/Downtrail-0.4.0-setup-x64.exe">安装程序</a></b><br>
      <sub>7.8 MB。会把 Downtrail 加入开始菜单和“发送到”。可在 设置 → 关于 中自行更新。</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/Downtrail-0.4.0-windows-x64.zip"><img src="assets/readme/portable.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/Downtrail-0.4.0-windows-x64.zip">便携 zip</a></b><br>
      <sub>8.2 MB。无需安装：解压后运行 Downtrail.exe。在 U 盘上使用时，在它旁边新建一个名为 <code>portable</code> 的空文件。</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://addons.mozilla.org/firefox/addon/downtrail/"><img src="assets/readme/browser-extension.svg" width="64" alt=""></a><br>
      <b><a href="https://addons.mozilla.org/firefox/addon/downtrail/">Firefox 附加组件</a></b><br>
      <sub>来自 Firefox 附加组件商店。Chrome、Edge 等 Chromium 浏览器请下载<a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.0/downtrail-extension-chrome-0.1.10.zip">扩展 zip</a>（<a href="#install-unpacked">安装方法</a>）。</sub>
    </td>
  </tr>
</table>

已经安装？设置 → 关于 → **立即更新** 会在原位置安装最新版本。旧版本和校验和见[发布页面](https://github.com/smirsyad/downtrail/releases)。

## 功能亮点

<p align="center"><a href="docs/video/downtrail-highlights.mp4"><img src="docs/video/preview.webp" alt="60 秒的 Downtrail 功能演示：单个文件多连接、单连接与八连接对比、连接详情面板、立即或定时开始下载、队列与计划任务、切换主题、下载用量以及 CPU 与内存占用。视频中的文字为英文。" width="800"></a></p>
<p align="center"><a href="docs/video/downtrail-highlights.mp4">观看有声版（MP4，60 秒）</a></p>

## 截图

<p align="center"><img src="docs/screenshots/main-dark.png" alt="Downtrail 主窗口，深色 Graphite 主题：三个下载各约 7.8 MB/s；列表中有失败、暂停、排队和已完成的下载；侧边栏包含资料库、分类、标签、已保存视图和用量卡片；详情面板显示速度图表和 8 个连接。" width="100%"></p>

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/new-download.png" alt="“新建下载”对话框：链接已检查（3.19 GB，可续传，多连接），可选择完成后的操作、文件名、可选校验和、文件夹、连接数和队列。"></td>
    <td width="50%"><img src="docs/screenshots/context-menu.png" alt="已完成下载的右键菜单，每一项都有图标和快捷键。"></td>
  </tr>
  <tr>
    <td align="center">开始前先检查链接；可以选择完成后要做什么</td>
    <td align="center">右键即可执行所有操作，包括标签和单个下载的限速</td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/screenshots/usage.png" alt="最近 30 天的下载用量：总量、日均、每日柱状图，以及常用网站及其平均速度、文件类型和最忙时段。"></td>
    <td width="50%"><img src="docs/screenshots/settings.png" alt="设置窗口，包含常规、网络、外观、集成、规则和关于标签页；常规页按标题分组：应用（语言、关闭窗口时的行为、随 Windows 启动、复制的链接），然后是文件保存。"></td>
  </tr>
  <tr>
    <td align="center">下载了多少、从哪里、什么类型、在什么时候</td>
    <td align="center">断网后自动续传、自动重试失败的下载；网站规则有单独的标签页</td>
  </tr>
  <tr>
    <td colspan="2"><img src="docs/screenshots/main-light.png" alt="浅色 Daylight 主题的主窗口，三个下载正在进行，并显示详情面板。"></td>
  </tr>
  <tr>
    <td colspan="2" align="center">8 种浅色和深色主题；此处为 Daylight</td>
  </tr>
</table>

## 品牌

标志是一支快速下落的下载箭头，带有速度线，落在托盘上，配色为紫 → 蓝 → 青的渐变（`#8B5CFF → #5B7CFF → #17C3F2`）。

- 源文件：[assets/icon.svg](assets/icon.svg)
- 应用内静止时显示图标原图，下载时切换为矢量绘制（[src/ui/widgets.rs](src/ui/widgets.rs) `paint_logo`），速度线向下流动。下载期间，标志和文字标识后方会出现“曲速星空”：星星从箭头飞出，速度越快飞得越快，连接越多星星越多。
- 文字标识为文字颜色的 “Down” 加强调色的 “trail”，因此会跟随设置中选择的强调色；品牌渐变只出现在标志上。
- 界面其余部分保持简洁：侧边栏图标为单色（强调色标示当前选中项），颜色只用于表示状态：进度、活动指示点、状态徽章。
- 默认强调色为 “Downtrail” 靛蓝（`#6270FF`）。

修改 SVG 后，重新生成所有图标（窗口、`.exe`、扩展）：

```sh
cargo run --example gen_icons --features icons
```

## 功能

| 方面 | 说明 |
|---|---|
| **下载** | |
| 多连接下载 | 将文件分成最多 32 个部分，通过独立的 HTTP/1.1 连接并行下载（HTTP/2 会把它们挤进同一个连接），并直接写入预先分配大小的稀疏文件中的对应位置，大文件开始下载时无需等待磁盘 |
| 动态分段 | 一个连接完成后，会接手剩余最大部分的一半，避免末尾出现空闲连接 |
| 遵守限流 | 遇到 `429`/`503` 时减少连接数而不是直接失败；被拒绝的部分由空闲连接接手 |
| 暂停 / 继续 | 按部分保存进度；继续时每个部分从中断处接着下载，重启应用后也一样。如果服务器上的文件在此期间变了，下载会重新开始，而不是把两个版本混在一起 |
| 重试 | 每个连接按指数退避重试；持续有进展的连接会重置重试次数 |
| 网络恢复后继续 | 因断网而停止的下载在网络恢复后自动继续（默认开启） |
| 重试失败的下载 | 因服务器错误（5xx、限流）停止的下载会在 2、5、10 分钟后重试，最多 3 次，重启后依然有效（默认开启）。列表会显示重试时间，状态栏会统计数量 |
| 磁盘空间保护 | 当磁盘只剩最后 300 MB 时，下载会暂停并发出通知，而不是中途失败 |
| 按流量计费的网络和电池 | 设置 → 常规：继续、降速到 1 MB/s 或暂停；回到不计流量的 Wi-Fi 或接通电源后，暂停的下载会继续。状态栏会显示是否生效 |
| 保持电脑唤醒 | 有下载在运行时，Windows 不会自动睡眠；屏幕仍会照常关闭（设置 → 常规，默认开启） |
| 不支持分段的服务器 | 自动识别，改为单连接下载 |
| FTP | `ftp://` 链接（匿名或在链接中包含登录信息）：先检查大小和续传能力，服务器允许时使用多个连接 |
| 浏览器会话 | 从扩展发送的下载会使用网页的 Cookie、Referer 和 User-Agent；如果服务器拒绝这些标头，应用会只带 Cookie 重试 |
| **控制** | |
| 限速 | 全局限速（点击状态栏中的速度，或 设置 → 网络），按时段和星期限速（例如工作时间；设置 → 网络），按队列限速（由队列中正在运行的下载共享；队列；状态栏会显示是否生效），以及单个下载限速（右键 → 限速） |
| 队列和计划 | 可创建任意数量的队列，每个队列可设“同时下载数”、开始/停止时间和星期 |
| 定时开始 | 单个下载可以等到指定时间再开始（新建下载 → 指定时间）；若该时间在电脑关机时已过，会在下次启动时开始 |
| 失败之后 | 可从状态栏或按 Ctrl+K 一次重试所有失败的下载 |
| 打开方式… | 右键单击已完成的文件，用 Windows 自带的选择框选另一个程序打开 |
| 全部完成后 | 托盘菜单：全部完成后不执行操作、睡眠或关机 |
| 已存在的文件 | 保留两者（新文件自动改名）或替换；可在“新建下载”对话框中逐个设置，默认值在 设置 → 常规 |
| 网站规则和登录 | 设置 → 规则：为某个网站单独设置文件夹、连接数、限速和队列，由“新建下载”对话框使用（并提示规则已生效）。规则可以为需要登录的网站和 FTP 服务器保存登录信息；密码保存在 Windows 凭据管理器中，且只发送给该网站 |
| 删除 | “连同文件删除”会把文件移到回收站（可在 设置 → 常规 改为永久删除）；从列表移除可以撤销 |
| 校验和 | Downtrail 会查找下载网站发布的校验和（服务器标头、下载旁的 `SHA256SUMS` 类文件、GitHub 每个附件的 SHA-256，或网页上链接旁显示的哈希，由扩展读取），也可以粘贴你自己的校验和，并在下载完成后校验文件。列表、详情面板和通知会显示结果及来源；不匹配时可以重新下载或删除文件；右键可以再次校验或复制校验和。可在 设置 → 常规 中开关 |
| 病毒扫描 | 可选：Microsoft Defender 扫描每个已完成的文件，发现威胁时 Downtrail 会提醒你。扫描在你的电脑上进行 |
| 网络标记 (Mark of the Web) | 已完成的文件会像浏览器那样被标记为来自互联网，因此 SmartScreen 和 Office 的受保护的视图会在运行或打开前检查它们。从带标记的压缩包解压出的文件也会带上标记 |
| 解压缩 | 可选（设置 → 常规）：已完成的 `.zip`、`.7z`、`.rar`、`.tar` 或 `.tar.gz` 会解压到同名文件夹，并可选择之后删除压缩包；校验和不匹配的压缩包不会被解压，且不会写入新文件夹以外的位置 |
| **添加下载** | |
| 预先获取信息 | “新建下载”对话框在开始前获取文件名、大小和是否支持续传，并提示重复项 |
| 批量添加 | 一次粘贴多个链接，把链接或链接文件拖到窗口上，或让 Downtrail 提示你在其他应用中复制的链接。多个链接会显示为可勾选的列表，带有每个文件的大小、筛选框和按类型筛选；已在下载列表中的链接会标为“已添加过” |
| 范围链接 | `photo[001-120].jpg`（或 `[a-z]`）会展开为范围内的所有链接，并在对话框中显示数量（一次最多 1,000 个） |
| 文件名模板 | 设置 → 常规：用 `{name}`、`{ext}`、`{date}`、`{site}` 和 `{n}` 为你未命名的下载自动命名，并在对话框中预览 |
| 完成后 | 每个下载可选择：打开文件、在文件夹中显示，或运行你自己的命令（`{file}`、`{folder}`、`{name}`；需要在设置中允许命令） |
| 命令行和“发送到” | `Downtrail.exe --add <链接>`、链接列表和 `.url` 快捷方式，以及资源管理器中的 **发送到 → Downtrail**（参见[使用应用](#using-the-app)） |
| 分类 | 压缩包、文档、音乐、程序、视频、图片、其他；可选择把每种类型保存到下载文件夹中各自的子文件夹，文件夹名称可修改（设置 → 常规） |
| **视频** | |
| 流媒体（HLS 和 DASH） | `.m3u8` 或 `.mpd` 播放列表的链接由 Downtrail 自己下载，使用自己的连接、限速、暂停和继续：选择画质后，分片会同时获取多个并按顺序写入。支持加密（AES-128）和 fMP4 流。HLS 分片合成一个 `.ts` 文件；单独的音轨由视频包中的 ffmpeg 合并。直播或受保护（DRM）的流会以明确的话拒绝。无需额外安装，浏览器扩展会在弹出窗口中列出页面的流 |
| 视频网站（视频包） | 可选，默认关闭（设置 → 视频）。开启时会先列出将要获取的内容，再下载 [yt-dlp](https://github.com/yt-dlp/yt-dlp)、LGPL 版本的 [ffmpeg](https://github.com/BtbN/FFmpeg-Builds) 和 [Deno](https://github.com/denoland/deno)（约 150 MB），每个都用其发布页公布的 SHA-256 校验；电脑上已有的程序可以直接使用。粘贴 YouTube、Vimeo 或其他网站的视频页链接，新建下载会显示标题、时长和带大小的画质列表（优先 MP4）；视频会成为一条普通记录，有进度、暂停、继续、队列、计划任务、限速和“完成后”。播放列表和频道会打开为可勾选的列表，每次 200 个，可用 **再加载 200 个** 继续。关闭视频包时不下载任何内容，视频网站的链接只会得到一行安静的提示。这些程序独立运行，没有控制台窗口，并随 Downtrail 一起结束。关闭视频包后程序仍会保留，直到你选择 **删除已下载的程序** |
| 限制 | 受 DRM 保护的服务（Netflix、Disney+、Spotify 等）无法下载，也不支持直播。请遵守网站条款和你所在地的法律 |
| **日常使用** | |
| 列表 | 按添加日期排序，分为今天、昨天、本周早些时候和更早（点击标题可折叠）。已完成的文件显示 Windows 图标，搜索会高亮匹配内容，选中多行时会出现显示总大小和批量操作的工具栏 |
| 用量页面 | 点击侧边栏底部的用量卡片，或用 Ctrl+K 查找：最近 7 天、30 天或 12 个月的下载量、常用网站（及平均速度）、文件类型和最忙时段。只在你的电脑上统计 |
| 详情面板 | 在列表下方显示所选下载（`Ctrl+D` 显示或隐藏；拖动边缘调整大小），状态旁显示大小和进度或完成时间。**信息**（带峰值的速度图表、大小、剩余时间或完成时间、连接图），**连接**（每个部分的范围、进度和状态）和 **日志**（下载经历：重试、限流、校验和与扫描结果；未完成的下载在重启后仍保留最后 50 行）。较长的链接和路径会在中间省略，以保留文件名。失败通知和右键菜单中都有 **显示日志** |
| 侧边栏 | 资料库、分类和队列，各自显示数量（数量为零时淡出）。标签和已保存视图有各自的分区。队列会显示当前状态（“运行中 · 2/3”、“02:00 开始”、限速）；把下载拖到队列上即可移动；**+** 新建队列。*下载中* 周围的圆环会随总体进度填满。方向键在项目间移动，`Enter` 打开 |
| 顶部栏 | 添加、继续 / 暂停 / 移除（未选择时为 **全部继续** 和 **全部暂停**）、当前队列名称、带匹配数（“3 / 120”）的搜索、筛选、详情面板开关、队列（`Ctrl+Q`）和设置 |
| 标签 | 通过右键菜单为下载添加标签（“工作”“课程”）；标签显示在侧边栏和详情面板中，搜索也能找到（`#工作` 只搜索标签） |
| 筛选和视图 | 搜索框旁的漏斗按大小、添加日期和网站筛选，可与侧边栏和搜索组合；**保存视图** 会把这一组合以名称保存到侧边栏 |
| 命令面板 | **Ctrl+K**：输入命令、位置（队列、分类、标签、视图）、主题或文件名的一部分，然后按 Enter |
| 状态栏 | 总速度和限速（点击修改；定时限速会显示截止时间）、进行中、排队和已完成的数量（点击筛选列表）、剩余时间、下一个计划队列、剩余磁盘空间（点击打开文件夹）以及浏览器集成状态 |
| 导出和导入 | 设置 → 常规：把下载列表、队列和设置导出为一个文件，用于备份或迁移到其他电脑 |
| 主题 | 8 种主题（Graphite、Midnight、Abyss、Ember、Daylight、Paper、Frost、高对比度）以及 *跟随系统*，另有六种强调色；切换时整个界面平滑过渡。`Ctrl +` / `Ctrl −` 调整界面大小 |
| 语言 | English、Bahasa Indonesia、Español、Deutsch、Français、简体中文、日本語；默认跟随系统语言 |
| 系统托盘 | 关闭窗口时会询问一次是最小化到托盘（下载继续，浏览器链接仍可送达）还是退出；选择会被记住，可在 设置 → 常规 中修改。托盘菜单包含全部暂停/继续、最近的下载和 *全部完成后*，任务栏按钮显示总体进度和正在下载的数量。其预览窗口有 **全部暂停** / **全部继续** 按钮，右键可选择新建下载、下载已复制的链接和打开下载文件夹 |
| 开机启动 | 可选（设置 → 常规）：登录时启动 Downtrail，默认直接进入托盘（*启动时最小化*）。使用当前用户的 Run 项，因此也会出现在任务管理器的启动应用中，并尊重在那里所做的关闭操作 |
| 屏幕阅读器 | 列表、工具栏、侧边栏、状态栏、详情面板、对话框和设置都为讲述人和 NVDA 提供了名称和状态，通知出现时会被朗读 |
| 便携模式 | 在 `Downtrail.exe` 旁放一个名为 `portable` 的空文件，所有数据都会保存在旁边的 `data` 文件夹中（适合 U 盘） |
| 更新 | 设置 → 关于 会在 GitHub 有新版本时提示（启动时和每天一次，可关闭）。**立即更新** 会下载安装程序、校验、安装并重启 Downtrail；**更新日志** 显示版本说明 |
| 紧凑标题栏 | 默认开启：用应用自己的标题栏替换系统标题栏，包含最小化/最大化/关闭，可拖动移动、双击最大化并拖动边缘调整大小 |

动画用于体现因果关系：下载时星星在标志后方流动，对话框从你点击的位置展开，一张卡片从 **下载** 按钮飞入新行，被移除的行飞进回收站，播放和暂停相互变形，校验结果像印章一样出现，打破最高速度时会闪现“新纪录”，图标也会对悬停和点击做出轻微反应。所有动画都经过 [src/ui/anim.rs](src/ui/anim.rs)，因此 **设置 → 外观 → 动画速度 / 减少动态效果** 可以统一控制。如果 Windows 中的动画效果已关闭，减少动态效果会自动开启。

<a id="browser-extension"></a>
## 浏览器扩展

[extension/](extension) 文件夹包含适用于 Chrome、Edge、Brave、Opera 及其他 Chromium 浏览器的 Manifest V3 扩展。Firefox（140 或更高版本）使用以后台脚本代替 Service Worker 的打包版本（见下文）。

功能：

- **接管下载。** 点击类型在列表中的下载链接（zip、exe、mp4、pdf……）或大于 25 MB 的文件时，会取消浏览器下载，并在 Downtrail 的 *新建下载* 对话框中打开该链接及网页的 Cookie。如果应用未运行，浏览器会照常下载。
- **右键菜单。** *使用 Downtrail 下载链接*、*使用 Downtrail 下载媒体*（图片、视频、音频）和 *下载此页面上的所有链接……*
- **弹出窗口。** 显示连接状态、接管开关、发送链接的输入框，以及发送当前页面所有可下载链接的按钮。
- **此页面上的视频和流。** 弹出窗口列出页面正在播放的视频文件（包括嵌入式播放器中的）以及页面分段加载的流（HLS 和 DASH），每个都有下载按钮；流由 Downtrail 自己下载。开启视频包后，**发送此页面的视频** 会发送页面链接，让 Downtrail 去查找视频。Chromium 内核浏览器在 YouTube 上隐藏该按钮，Firefox 会显示。
- **所选内容中的链接。** 选中含有链接的文字，右键并选择 *下载所选内容中的链接*。
- **来自网页的校验和。** 发送一个链接或页面上的所有链接时，扩展会在该页面查找每个链接旁边或注明其文件名的行中显示的校验和，只传递这些哈希，让 Downtrail 校验下载完成的文件。如果无法判断哪个哈希属于哪个文件（旁边有多个，或两个链接共用一个），该文件不会附带校验和。
- **选项页。** 应用端口、文件类型、大小阈值、排除的网站和 Cookie 共享。

<a id="install-unpacked"></a>
### 安装（未打包）

**Chrome / Edge / Brave**
1. 打开 `chrome://extensions`（或 `edge://extensions`）。
2. 开启 **开发者模式**。
3. 点击 **加载已解压的扩展程序** 并选择文件夹：先解压发布页上的[扩展 zip](https://github.com/smirsyad/downtrail/releases/download/v0.4.0/downtrail-extension-chrome-0.1.10.zip)，或者使用仓库中的 `extension` 文件夹。
4. 将 Downtrail 图标固定到工具栏。

**Firefox**

请从 [Firefox 附加组件商店](https://addons.mozilla.org/firefox/addon/downtrail/)安装。如果想试用从源代码构建的版本：
1. 打开 `about:debugging#/runtime/this-firefox`。
2. 运行 `scripts\package-extension.ps1`（参见[打包](#packaging-for-the-stores)），然后点击 **Load Temporary Add-on…** 并选择 `dist\downtrail-extension-firefox-<版本>.zip`。
3. Firefox 会在授予网站访问权限前询问；请允许，以便扩展访问应用并读取 Cookie。

扩展通过 `http://127.0.0.1:15160` 与应用通信。如果在应用中更改了端口（设置 → 集成），也请在扩展选项中同步修改。

<a id="packaging-for-the-stores"></a>
### 为应用商店打包

```powershell
powershell -ExecutionPolicy Bypass -File scripts\package-extension.ps1
```

此命令会在 `dist\` 中生成两个 zip，各自带有对应商店所需的 manifest：

| 文件 | 上传到 | manifest 差异 |
|---|---|---|
| `downtrail-extension-chrome-<版本>.zip` | Chrome 应用商店、Microsoft Edge 加载项 | 仅 `background.service_worker`；移除了 Firefox 专用键 |
| `downtrail-extension-firefox-<版本>.zip` | addons.mozilla.org | `background.scripts`、附加组件 ID、`data_collection_permissions: none` |

每次上传前请提升 `extension/manifest.json` 中的 `version`；商店会拒绝已提交过的版本号。

### 商店资料

[store/](store) 包含提交所需的全部内容：[商店介绍、权限说明和数据使用回答](store/listing.md)、[隐私政策](store/privacy-policy.md)（以及可托管的 [HTML 版本](store/privacy-policy.html)），以及 `store/assets` 中的图片（五张 1280×800 截图、440×280 和 1400×560 宣传图，以及商店图标）。这些图片由 `scripts\render-store-assets.ps1` 根据 `store/src/*.html` 生成。

### 隐私

- 链接和 Cookie 只会发送到你自己电脑上的应用（`127.0.0.1`）。
- Cookie 只在发送单个链接时发送，只针对该链接所在的网站，并可在选项中关闭。
- 网页本身只会传递所发送链接的校验和，绝不会传递网页文本。
- 下载完成后，应用会从保存的数据中删除该下载的 Cookie。
- 未经你在应用中确认，不会下载任何内容。

## 性能

Downtrail 旨在拥有大量历史记录时依然保持流畅。以下数据在 Windows 11 上用模拟 6–12 个月重度使用的数据测得（10,000 和 30,000 个下载，未完成的带有日志），基于 0.2.8 之后的版本：

| | 10,000 个下载 | 30,000 个下载 |
|---|---|---|
| 启动到窗口出现 | 约 0.3 秒 | 约 0.3–1.0 秒 |
| 每帧应用工作量 | 0.7–1.1 毫秒 | 0.9–1.5 毫秒 |
| 空闲时 CPU（前台 / 最小化） | 约 0–1% / 0% | 约 0–1% / 0% |
| 3 个下载进行中的 CPU（前台 / 后台） | 单核约 22–25% / 约 7% | 约 25% / 约 6% |
| 状态文件 / 保存耗时 | 3.9 MB / 18 毫秒 | 11.8 MB / 49 毫秒 |

做法：
- **增量行：** 列表缓存显示行，只重新读取正在运行或有变化的下载（[src/ui/rows.rs](src/ui/rows.rs)）；一个全局变更计数器会在没有变化时告知列表，因此再长的历史也不会增加每帧开销。筛选、排序和侧边栏计数只在相关数据变化时重新计算，且只为屏幕上可见的行播放动画。
- **帧率控制：** 只有画面在动时才持续重绘，前台最高 60 fps，后台 30 fps。最小化或在托盘中的窗口完全不绘制；下载继续进行，恢复窗口时再追上进度（托盘中有一个下载进行时实测 CPU 0.3%）。
- **托盘无忙等待：** “最小化到托盘”会最小化窗口并移除任务栏按钮，而不是隐藏窗口。否则 eframe 会以 100% CPU 忙等 Windows 永远不会发给隐藏窗口的重绘。
- **渲染器：** GPU 支持时使用 wgpu + Vulkan，否则使用 Direct3D 12（包括没有可用 GPU 的电脑和虚拟机上的 Windows 软件渲染器 WARP），OpenGL 作为最后选择。Windows 的 OpenGL 驱动会忙等显示（120 fps 时实测约 100%，而其他方式约为单核 22%），因此只作为后备。如果某个渲染器启动失败，Downtrail 会用下一个渲染器重新启动。在有两块显卡的笔记本上会请求集成显卡，让独立显卡保持休眠。
- **内存：** 窗口打开时约 200 MB（任务管理器；30,000 个下载时约 260 MB），最小化或在托盘中时为 2–20 MB，此时空闲内存会交还给 Windows。字体按需从磁盘读取，而不是复制到内存中。
- **磁盘写入：** 每个连接最多缓冲 256 KB，至少每 150 毫秒写入一次，且不在异步线程中进行，避免大量高速连接变成成千上万次小写入。
- **保存：** 已完成的下载会丢弃按连接划分的分段图，状态文件为紧凑 JSON，保存不在异步线程中进行。正在进行的下载每 15 秒保存一次进度，即使崩溃也损失很少。

诊断（环境变量）：
- `BYTERUSH_PERF=<文件>` 每 5 秒向 `<文件>` 追加各部分耗时（平均、p95、最大）和重绘原因。
- `BYTERUSH_RENDERER=glow|vulkan|dx12` 强制使用指定渲染器；`BYTERUSH_SOFTWARE=1` 使用 Windows 软件渲染器。
- `BYTERUSH_DATA_DIR=<文件夹>` 运行一个独立副本，数据保存在该文件夹中，可与已安装的 Downtrail 并存且互不影响（不交给已运行实例，也不修改开机启动）。便于测试和测量。
- 设置 `BYTERUSH_PERF` 后，日志还会记录启动步骤、帧间隔（`ui.frame_gap`）和延迟帧（“hitch”）。
- `BYTERUSH_BENCH_STATE=<state.json> cargo test --release bench_history -- --ignored --nocapture` 测量指定历史记录的加载和保存耗时。

## 语言

界面文本位于 [locales/](locales)，每种语言一个 JSON 文件，在构建时嵌入。添加一种语言：

1. 将 `locales/en.json` 复制为 `locales/<代码>.json` 并翻译其中的值。保留所有 `{占位符}`。
2. 在 [src/i18n.rs](src/i18n.rs) 的 `Language` 中添加一个变体（`ALL`、`native_name`、`source` 和 `detect`）。
3. 运行 `cargo test`。如果有键缺失、多余、为空，或占位符与英文不同，测试会失败。

中文和日文使用 Windows 自带字体（微软雅黑、Yu Gothic）作为后备字体，因此这些文字的文件名在任何界面语言下都能正常显示。

<a id="using-the-app"></a>
## 使用应用

- **添加**：`Ctrl+N`、**添加** 按钮、在窗口任意位置粘贴链接（`Ctrl+V`），或把链接或链接文件拖到窗口上
- **在对话框中开始**：`Ctrl+Enter`
- **搜索**：`Ctrl+F`
- **选择**：单击、`Ctrl`+单击、`Shift`+单击、`Ctrl+A`；方向键、`Home`、`End`、`PgUp`、`PgDn` 移动，`Shift` + 方向键扩展选择
- **Enter** 或 **双击** 打开已完成的文件（或暂停/继续进行中的下载），**空格** 暂停或继续所选项，**Ctrl+C** 复制其链接
- **Delete** 从列表中移除所选项（文件保留），**Shift+Delete** 同时删除文件
- **Ctrl+K** 打开命令面板，**Ctrl+D** 显示或隐藏详情面板，**Ctrl+Q** 打开队列，**Ctrl+,** 打开设置；**Ctrl +**、**Ctrl −**、**Ctrl 0** 调整界面大小
- 将行 **拖动** 到侧边栏中的队列即可移动；把已完成的文件拖出窗口可放到资源管理器或其他应用
- **右键** 单击一行可打开、在文件夹中显示、显示日志、继续、暂停、刷新链接、重新下载、移到队列、限速、复制链接、重新校验、复制校验和以及删除
- **F1**（或 `?`）列出所有快捷键

通过命令行或脚本：

```sh
Downtrail.exe --add https://example.com/file.zip      # 一个链接（重复 --add 可添加更多）
Downtrail.exe links.txt                               # 文本文件或 .url 快捷方式中的所有链接
curl -X POST http://127.0.0.1:15160/add -d '{"url":"https://example.com/file.zip"}'
```

如果 Downtrail 已在运行，链接会发送给它；否则它会启动并在“新建下载”对话框中显示这些链接。安装程序还会把 Downtrail 添加到资源管理器的 **发送到** 菜单（选择 `.url` 快捷方式或链接列表 → 发送到 → Downtrail）。

## 构建

```sh
cargo run --release
cargo test
```

使用默认的 MSVC 工具链（已安装 Visual Studio Build Tools）时无需额外配置。使用 `x86_64-pc-windows-gnu` 工具链时，请安装 MinGW-w64（例如 `winget install BrechtSanders.WinLibs.POSIX.MSVCRT`），将 [.cargo/config.example.toml](.cargo/config.example.toml) 复制为 `.cargo/config.toml` 并填写路径。

应用数据（下载列表、队列、设置）保存在 `%APPDATA%\Downtrail\Downtrail\data\state.json`（便携模式下为 exe 旁的 `data\`）。下载进行时，进度每 15 秒写入旁边的小文件 `progress.json`，无需每次重写全部历史。

### 安装程序

```powershell
winget install JRSoftware.InnoSetup   # 只需一次；需要 Inno Setup 6.7 或更高版本
scripts\build-installer.ps1           # 先构建发布版 exe，再生成 dist\Downtrail-<版本>-setup-x64.exe
```

安装程序（[installer/downtrail.iss](installer/downtrail.iss)）：

- 默认为当前用户安装，无需管理员权限（`%LOCALAPPDATA%\Programs\Downtrail`），也可选择为所有用户安装到 Program Files；
- 添加带有应用通知 ID 的开始菜单快捷方式（可选桌面快捷方式），让 Windows 通知和任务栏分组正常工作；
- 支持 7 种语言，并跟随 Windows 的浅色或深色模式；
- 在更新或卸载前，请正在运行的 Downtrail 保存并退出；
- 卸载时会询问是否同时删除下载列表和设置（已下载的文件永远不会被删除）。

静默安装：`Downtrail-<版本>-setup-x64.exe /VERYSILENT /CURRENTUSER`。安装程序和便携 zip 都附带 [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt)（可从 设置 → 关于 打开）；依赖变化时用 `python scripts/gen-third-party-licenses.py` 重新生成。安装向导的图片由 `scripts\render-installer-art.ps1` 根据标志生成。

## 代码结构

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

（代码结构保留英文，与代码中的注释一致。）

## 许可证

[MIT](LICENSE)
