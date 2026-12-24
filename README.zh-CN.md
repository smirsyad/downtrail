<p align="center"><a href="README.md">English</a> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.es.md">Español</a> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <b>简体中文</b> · <a href="README.ja.md">日本語</a></p>

<p align="center"><img src="assets/readme/logo.svg" width="112" alt="Downtrail 标志"></p>

<h1 align="center">Downtrail</h1>
<p align="center">一款快速的多连接桌面下载管理器，拥有动画界面和配套的浏览器扩展。</p>

Downtrail 使用 Rust 编写。功能参考了 [AB Download Manager](https://github.com/amir1376/ab-download-manager)，界面为独立设计。界面基于 **egui/eframe**，网络部分使用 **tokio** + **reqwest**（rustls TLS）。

在 0.3.0 版本之前，Downtrail 名为 **ByteRush**；更新后下载列表和设置都会保留。

## 下载

适用于 Windows 10 和 11（x64）的 Downtrail 0.4.3。

<table>
  <tr>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.3/Downtrail-0.4.3-setup-x64.exe"><img src="assets/readme/installer.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.3/Downtrail-0.4.3-setup-x64.exe">安装程序</a></b><br>
      <sub>8.2 MB。会把 Downtrail 加入开始菜单和“发送到”。可在 设置 → 关于 中自行更新。</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.3/Downtrail-0.4.3-windows-x64.zip"><img src="assets/readme/portable.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.3/Downtrail-0.4.3-windows-x64.zip">便携 zip</a></b><br>
      <sub>8.8 MB。无需安装：解压后运行 Downtrail.exe。在 U 盘上使用时，在它旁边新建一个名为 <code>portable</code> 的空文件。</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://addons.mozilla.org/firefox/addon/downtrail/"><img src="assets/readme/browser-extension.svg" width="64" alt=""></a><br>
      <b><a href="https://addons.mozilla.org/firefox/addon/downtrail/">Firefox 附加组件</a></b><br>
      <sub>来自 Firefox 附加组件商店。Chrome、Edge 等 Chromium 浏览器请下载<a href="https://github.com/smirsyad/downtrail/releases/download/v0.4.3/downtrail-extension-chrome-0.1.12.zip">扩展 zip</a>（<a href="#install-unpacked">安装方法</a>）。</sub>
    </td>
  </tr>
</table>

已经安装？设置 → 关于 → **立即更新** 会在原位置安装最新版本。旧版本和校验和见[发布页面](https://github.com/smirsyad/downtrail/releases)。

## 功能亮点

- **快。** 每个文件最多 32 个连接。完成的连接会接手剩余最大分段的一半，没有连接闲着。重启后和断网后，下载都会继续。
- **视频。** HLS 和 DASH 流无需额外组件即可下载。可选的视频包加入 YouTube 等视频网站，列出画质和大小，播放列表可在列表中勾选。
- **浏览器扩展。** Chrome、Edge 和 Firefox 会连同页面的 Cookie 发送下载，列出页面播放的视频和流，并发送所选文字中的链接。
- **队列和计划。** 队列数量不限，各有自己的时间；可按队列或按下载限速，也可为指定时段限速；单个下载还能设定开始时间。
- **检查保存的文件。** 找到网站公布的校验值并验证文件。可选 Microsoft Defender 扫描，并保留网络标记，让 SmartScreen 仍会检查。
- **什么都能添加。** 一次粘贴多个链接，写一个范围（`photo[001-120].jpg`），使用 FTP，或 Google Drive、Dropbox 和 SharePoint 的分享链接。在带大小和筛选框的列表里勾选想要的。
- **完成后井井有条。** 解压 `.zip`、`.7z`、`.rar` 和 `.tar`。分类、标签、保存的视图、每个下载各自的“完成后”操作，还有用 `Ctrl+K` 找到任何命令。
- **私密。** 无需账号，没有统计分析。使用情况只留在你的电脑上，网站密码保存在 Windows 凭据管理器里，视频包在你开启之前保持关闭。
- **轻。** 窗口打开时约 200 MB，在托盘里 2 到 20 MB，列表里有 30,000 个下载时依然流畅（[具体数字](docs/development.zh-CN.md#performance)）。
- **为日常使用而做。** 8 套主题，用动效说明发生了什么（开启“减少动态效果”后会停止），7 种语言，支持屏幕阅读器，还有便携模式。
- **一眼看清。** 列表旁的轨迹线显示每个下载在做什么：校验或解压、等待重试、距开始时间的倒计时，或在视野之外下载。已完成的下载显示用时和平均速度，还可开启提示音。

全部功能见[功能](docs/features.zh-CN.md)。

<p align="center"><a href="docs/video/downtrail-highlights.mp4"><img src="docs/video/preview.webp" alt="60 秒的 Downtrail 功能演示：单连接与八连接对比、沿轨迹线排列的下载列表、详情面板、选择视频画质、抓取页面上的全部文件、队列与计划任务、下载用量，以及深色与浅色主题切换。视频中的文字为英文。" width="800"></a></p>
<p align="center"><a href="docs/video/downtrail-highlights.mp4">观看有声版（MP4，60 秒）</a></p>

## 截图

<p align="center"><img src="docs/screenshots/main-dark.png" alt="Downtrail 主窗口，深色 Graphite 主题：三个下载各约 8.1 MB/s；列表中有失败、暂停、排队和已完成的下载；侧边栏包含资料库、分类、标签、已保存视图和用量卡片；详情面板显示速度图表和 8 个连接。" width="100%"></p>

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/new-download.png" alt="“新建下载”对话框：链接已检查（3.19 GB，可续传，多连接），显示文件名、文件夹，以及用于设置连接数、开始时间和队列的“更多选项”。"></td>
    <td width="50%"><img src="docs/screenshots/context-menu.png" alt="已完成下载的右键菜单，每一项都有图标和快捷键。"></td>
  </tr>
  <tr>
    <td align="center">开始前先检查链接；可以选择完成后要做什么</td>
    <td align="center">右键只显示适用于该下载的操作，复制操作集中在一处</td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/screenshots/usage.png" alt="最近 30 天的下载用量：总量、日均、每日柱状图，以及常用网站、文件类型和最忙时段。"></td>
    <td width="50%"><img src="docs/screenshots/settings.png" alt="带搜索框的设置窗口，包含常规、网络、外观、集成、规则、视频和关于标签页；常规页按标题分组：应用（语言、关闭窗口时的行为、随 Windows 启动、复制的链接），然后是文件保存。"></td>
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

<a id="browser-extension"></a>
## 浏览器扩展

[extension/](extension) 文件夹包含适用于 Chrome、Edge、Brave、Opera 及其他 Chromium 浏览器的 Manifest V3 扩展。Firefox（140 或更高版本）使用以后台脚本代替 Service Worker 的打包版本（见下文）。

功能：

- **接管下载。** 点击类型在列表中的下载链接（zip、exe、mp4、pdf……）或大于 25 MB 的文件时，会取消浏览器下载，并在 Downtrail 的 *新建下载* 对话框中打开该链接及网页的 Cookie。如果应用未运行，浏览器会照常下载。
- **右键菜单。** *使用 Downtrail 下载链接*、*使用 Downtrail 下载媒体*（图片、视频、音频）和 *下载此页面上的所有链接……*
- **弹出窗口。** 显示连接状态、接管开关、发送链接的输入框，以及发送当前页面所有可下载链接的按钮。
- **此页面上的视频和流。** 弹出窗口列出页面正在播放的视频文件（包括嵌入式播放器中的）以及页面分段加载的流（HLS 和 DASH），每个都有下载按钮；流由 Downtrail 自己下载。开启视频包后，**发送此页面的视频** 会发送页面链接，让 Downtrail 去查找视频。Chromium 内核浏览器在 YouTube 上隐藏该按钮，Firefox 会显示。
- **“下载视频”按钮。** 显示在页面每个视频播放器旁，从不遮挡画面，使用网页本身的配色；× 可隐藏，也可在选项页关闭。Chromium 浏览器在 YouTube 上不显示。
- **所选内容中的链接。** 选中含有链接的文字，右键并选择 *下载所选内容中的链接*。
- **来自网页的校验和。** 发送一个链接或页面上的所有链接时，扩展会在该页面查找每个链接旁边或注明其文件名的行中显示的校验和，只传递这些哈希，让 Downtrail 校验下载完成的文件。如果无法判断哪个哈希属于哪个文件（旁边有多个，或两个链接共用一个），该文件不会附带校验和。
- **选项页。** 应用端口、文件类型、大小阈值、排除的网站和 Cookie 共享。

<a id="install-unpacked"></a>
### 安装（未打包）

**Chrome / Edge / Brave**
1. 打开 `chrome://extensions`（或 `edge://extensions`）。
2. 开启 **开发者模式**。
3. 点击 **加载已解压的扩展程序** 并选择文件夹：先解压发布页上的[扩展 zip](https://github.com/smirsyad/downtrail/releases/download/v0.4.3/downtrail-extension-chrome-0.1.12.zip)，或者使用仓库中的 `extension` 文件夹。
4. 将 Downtrail 图标固定到工具栏。

**Firefox**

请从 [Firefox 附加组件商店](https://addons.mozilla.org/firefox/addon/downtrail/)安装。如果想试用从源代码构建的版本：
1. 打开 `about:debugging#/runtime/this-firefox`。
2. 运行 `scripts\package-extension.ps1`（参见[打包](docs/development.zh-CN.md#packaging-for-the-stores)），然后点击 **Load Temporary Add-on…** 并选择 `dist\downtrail-extension-firefox-<版本>.zip`。
3. Firefox 会在授予网站访问权限前询问；请允许，以便扩展访问应用并读取 Cookie。

扩展通过 `http://127.0.0.1:15160` 与应用通信。如果在应用中更改了端口（设置 → 集成），也请在扩展选项中同步修改。

### 隐私

- 链接和 Cookie 只会发送到你自己电脑上的应用（`127.0.0.1`）。
- Cookie 只在发送单个链接时发送，只针对该链接所在的网站，并可在选项中关闭。
- 网页本身只会传递所发送链接的校验和，绝不会传递网页文本。
- 下载完成后，应用会从保存的数据中删除该下载的 Cookie。
- 未经你在应用中确认，不会下载任何内容。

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

## 更多

- [功能](docs/features.zh-CN.md)：Downtrail 的全部功能，按领域分类
- [开发](docs/development.zh-CN.md)：从源码构建、安装程序、代码结构、打包扩展、性能数据、添加语言、品牌

## 许可证

[MIT](LICENSE)
