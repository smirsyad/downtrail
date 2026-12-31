<p align="center"><a href="README.md">English</a> · <a href="README.id.md">Bahasa Indonesia</a> · <a href="README.es.md">Español</a> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <b>简体中文</b> · <a href="README.ja.md">日本語</a></p>

<h1 align="center"><img src="assets/readme/banner.svg" width="800" alt="Downtrail"></h1>
<p align="center">适用于 Windows 10 和 11 的免费开源下载管理器，会核对网站公布的校验值，并可用手机遥控，无需账号。高速多连接下载，支持 HLS/DASH 和视频网站，提供 Firefox、Chrome 和 Edge 浏览器扩展以及安卓遥控应用。</p>

<p align="center"><a href="#下载"><b>下载</b></a> · <a href="#在手机上掌握下载"><b>手机遥控</b></a> · <a href="#功能亮点"><b>功能亮点</b></a> · <a href="#截图"><b>截图</b></a> · <a href="#浏览器扩展"><b>浏览器扩展</b></a> · <a href="#使用应用"><b>使用应用</b></a></p>

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## 下载

适用于 Windows 10 和 11 的 Downtrail 0.6.3。下面的按钮适用于 x64 电脑；ARM64 电脑请使用[安装程序](https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-setup-arm64.exe)或[便携版 zip](https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-windows-arm64.zip)。ARM64 版本尚未在 ARM 硬件上测试过。

<table>
  <tr>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-setup-x64.exe"><img src="assets/readme/installer.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-setup-x64.exe">安装程序</a></b><br>
      <sub>8.7 MB。会把 Downtrail 加入开始菜单和“发送到”。可在 设置 → 关于 中自行更新。</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-windows-x64.zip"><img src="assets/readme/portable.svg" width="64" alt=""></a><br>
      <b><a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.3-windows-x64.zip">便携 zip</a></b><br>
      <sub>9.8 MB。无需安装：解压后运行 Downtrail.exe。在 U 盘上使用时，在它旁边新建一个名为 <code>portable</code> 的空文件。</sub>
    </td>
    <td width="33%" align="center" valign="top">
      <a href="https://addons.mozilla.org/firefox/addon/downtrail/"><img src="assets/readme/browser-extension.svg" width="64" alt=""></a><br>
      <b><a href="https://addons.mozilla.org/firefox/addon/downtrail/">Firefox 附加组件</a></b><br>
      <sub>来自 Firefox 附加组件商店。Chrome、Edge 等 Chromium 浏览器请下载<a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/downtrail-extension-chrome-0.1.19.zip">扩展 zip</a>（<a href="#安装未打包">安装方法</a>）。</sub>
    </td>
  </tr>
</table>

已经安装？设置 → 关于 → **立即更新** 会在原位置安装最新版本。旧版本和校验和见[发布页面](https://github.com/smirsyad/downtrail/releases)。

使用 [Scoop](https://scoop.sh) 会安装便携版，并可用 `scoop update` 更新：

```sh
scoop bucket add downtrail https://github.com/smirsyad/scoop-bucket
scoop install downtrail
```

<p align="center"><a href="docs/video/downtrail-highlights.mp4"><img src="docs/video/preview.webp" alt="像线路图一样绘制的 71 秒 Downtrail 介绍：添加链接、最多 32 个连接、下载列表、队列、视频画质和浏览器扩展。还展示校验值检查和手机遥控，最后介绍代理、分类规则和历史记录。" width="800"></a></p>
<p align="center"><a href="docs/video/downtrail-highlights.mp4">观看有声版（MP4，71 秒）</a></p>

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## 在手机上掌握下载

<p align="center"><img src="assets/readme/remote.svg" width="800" alt="示意图：电脑和手机上显示同一份下载列表，两者由一条加密线路相连。"></p>

0.6.0 新增的 **Downtrail 安卓版** 是电脑上 Downtrail 的遥控器。文件保存在电脑上，而不是手机上。

- **实时查看。** 速度、剩余时间和每个文件的分块情况。
- **随手控制。** 在房间另一头也能暂停、继续、重试或移除下载。在手机上移除不会删除文件。
- **发送链接。** 从手机浏览器或其他应用分享链接，由电脑来下载。
- **完成后通知你。** 下载完成或失败时会收到通知，还可以暂停电脑上的下载，启动或停止队列。
- **自动找回电脑。** 路由器给电脑换了新地址，应用也能找到它，无需重新配对。快捷设置磁贴可让电脑暂停一小时。
- **数据不出家门。** 扫码配对，加密连接，只走你自己的网络。无需账号，没有服务器。可在电脑上把某部手机设为仅查看。

<p align="center"><a href="https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.2-android.apk"><b>下载安卓 APK</b></a>（1.8 MB，Android 8 或更高版本） · <a href="#android-app">三步完成设置</a></p>

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## 功能亮点

<p align="center"><img src="assets/readme/journey.zh-CN.svg" width="800" alt="下载经过的站点：排队中、连接中、下载中、正在检查、已完成。"></p>

- **快。** 每个文件最多 32 个连接。完成的连接会接手剩余最大分段的一半，没有连接闲着。重启后和断网后，下载都会继续。
- **视频。** HLS 和 DASH 流无需额外组件即可下载。可选的视频包加入 YouTube 等视频网站，列出画质和大小，播放列表可在列表中勾选。
- **浏览器扩展。** Chrome、Edge 和 Firefox 会连同页面的 Cookie 发送下载，列出页面播放的视频和流，并发送所选文字中的链接。
- **队列和计划。** 队列数量不限，各有自己的时间；可按队列或按下载限速，也可为指定时段限速；单个下载还能设定开始时间。
- **检查保存的文件。** 找到网站公布的校验值并验证文件。可选 Microsoft Defender 扫描，并保留网络标记，让 SmartScreen 仍会检查。
- **一眼看清。** 列表旁的轨迹线显示每个下载在做什么：校验或解压、等待重试、距开始时间的倒计时，或在视野之外下载。已完成的下载显示用时和平均速度。简短的提示音会告诉你发生了什么：下载或队列完成、下载失败、文件可能不安全；这些声音可以关闭。
- **带上你的列表。** 可从 aria2 或 Motrix 会话文件、IDM 导出文件、Gopeed 的数据库、从 AB Download Manager 复制的 JSON 链接文本文件或浏览器自带的下载列表导入。由你挑选要添加的项目；已完成的文件显示为已完成，其余处于暂停状态。
- **贴合你的环境。** 分类规则按名称把文件放进不同文件夹，下载可经由 HTTP 或 SOCKS5 代理，移除过的下载可在历史记录中找回并重新下载。一起添加的链接可以归为一个有名称的分组，只占一行；`ftps://` 链接用法与 `ftp://` 相同，但经过加密。
- **有迹可循。** 可以按来源页面的标题搜索下载，并重新打开那个页面。GitHub 发布版文件可以设为关注，有新版本时会提示。
- **手机遥控。** Downtrail 安卓版实时显示电脑上的下载，可以暂停和继续，并通过你自己的网络把链接发给电脑。

全部功能见[功能](docs/features.zh-CN.md)。

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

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
    <td width="50%"><img src="docs/screenshots/settings.png" alt="带搜索框的设置窗口，各页面像站点一样排在左侧，当前打开的是“常规”页。"></td>
  </tr>
  <tr>
    <td align="center">下载了多少、从哪里、什么类型、在什么时候</td>
    <td align="center">每个设置页面是侧边的一站，搜索可以找到任何选项</td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/screenshots/proxy.png" alt="网络设置：代理选项是一条线上的三站（跟随 Windows、不使用代理、手动设置），下面是代理地址、可选的登录信息和不走代理的网站。"></td>
    <td width="50%"><img src="docs/screenshots/sorting-rules.png" alt="规则页面：三条分类规则，每条包含文件名模式和目标文件夹。"></td>
  </tr>
  <tr>
    <td align="center">HTTP 或 SOCKS5 代理，可指定不走代理的网站</td>
    <td align="center">分类规则按名称把文件放进不同文件夹</td>
  </tr>
  <tr>
    <td colspan="2"><img src="docs/screenshots/history.png" alt="历史记录窗口：已移除的下载及其网站、移除日期和大小，每条都有重新下载按钮，并带搜索框。"></td>
  </tr>
  <tr>
    <td colspan="2" align="center">在历史记录中找回移除过的下载并重新下载</td>
  </tr>
  <tr>
    <td colspan="2"><img src="docs/screenshots/main-light.png" alt="浅色 Daylight 主题的主窗口，三个下载正在进行，并显示详情面板。"></td>
  </tr>
  <tr>
    <td colspan="2" align="center">8 种浅色和深色主题；此处为 Daylight</td>
  </tr>
</table>

<p align="center"><img src="assets/readme/themes.svg" width="800" alt="八种主题：Graphite、Midnight、Abyss、Ember、Daylight、Paper、Frost 和 High contrast。"></p>

<p align="center"><a href="docs/video/downtrail-rebrand.mp4"><img src="docs/video/rebrand-preview.webp" alt="从 ByteRush 到 Downtrail：新名称、新图标和线路图风格的新设计，前后对比。" width="800"></a></p>
<p align="center"><a href="docs/video/downtrail-rebrand.mp4">改名与全新设计，有声版（MP4，48 秒）</a></p>

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

<a id="android-app"></a>

## 安卓应用

Downtrail 安卓版用于查看和控制电脑上的下载，不会往手机上下载任何文件。

1. 在手机上下载 [APK](https://github.com/smirsyad/downtrail/releases/download/v0.6.3/Downtrail-0.6.2-android.apk) 并打开。Android 会要求你允许浏览器安装应用。需要 Android 8 或更高版本。
2. 在电脑上开启 **设置 → 浏览器集成 → 用手机控制**，然后选择 **配对手机**。如果 Windows 防火墙询问，请允许 Downtrail 访问专用网络。
3. 在应用中扫描二维码。手机需与电脑处于同一网络。

手机只与配对的电脑通信，连接经过加密，中间没有服务器。手机接收哪些信息见[隐私政策](https://smirsyad.github.io/downtrail/privacy-policy.html)（英文）。

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

<a id="browser-extension"></a>

## 浏览器扩展

[extension/](extension) 文件夹包含适用于 Chrome、Edge、Brave、Opera 及其他 Chromium 浏览器的 Manifest V3 扩展。Firefox（140 或更高版本）使用以后台脚本代替 Service Worker 的打包版本（见下文）。

### 安装（未打包）

**Chrome / Edge / Brave**
1. 打开 `chrome://extensions`（或 `edge://extensions`）。
2. 开启 **开发者模式**。
3. 点击 **加载已解压的扩展程序** 并选择文件夹：先解压发布页上的[扩展 zip](https://github.com/smirsyad/downtrail/releases/download/v0.6.3/downtrail-extension-chrome-0.1.19.zip)，或者使用仓库中的 `extension` 文件夹。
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

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## 使用应用

- **添加**：`Ctrl+N`、**添加** 按钮、在窗口任意位置粘贴链接（`Ctrl+V`），或把链接或链接文件拖到窗口上
- **在对话框中开始**：`Ctrl+Enter`
- **搜索**：`Ctrl+F`
- **选择**：单击、`Ctrl`+单击、`Shift`+单击、`Ctrl+A`；方向键、`Home`、`End`、`PgUp`、`PgDn` 移动，`Shift` + 方向键扩展选择
- **Enter** 或 **双击** 打开已完成的文件（或暂停/继续进行中的下载），**空格** 暂停或继续所选项，**Ctrl+C** 复制其链接
- **Delete** 从列表中移除所选项（文件保留），**Shift+Delete** 同时删除文件，**Ctrl+Z** 撤销刚才的移除
- **Ctrl+Enter** 在文件夹中显示所选文件
- **Ctrl+K** 打开命令面板，**Ctrl+D** 显示或隐藏详情面板，**Ctrl+Q** 打开队列，**Ctrl+,** 打开设置；**Ctrl +**、**Ctrl −**、**Ctrl 0** 调整界面大小
- 将行 **拖动** 到侧边栏中的队列即可移动；把已完成的文件拖出窗口可放到资源管理器或其他应用
- **右键** 单击一行可打开、在文件夹中显示、显示日志、继续、暂停、刷新链接、重新下载、移到队列、限速、复制链接、重新校验、复制校验和以及删除
- **F1**（或 `?`）列出所有快捷键

通过命令行或脚本：

```sh
Downtrail.exe --add https://example.com/file.zip      # 一个链接（重复 --add 可添加更多）
Downtrail.exe links.txt                               # 文本文件或 .url 快捷方式中的所有链接
curl -X POST http://127.0.0.1:15160/add -d '{"url":"https://example.com/file.zip"}'
Downtrail.exe https://example.com/file.zip --start --folder D:\Backups --name nightly.zip
Downtrail.exe --pause-all                             # 或 --resume-all
```

链接可用的选项：`--folder`、`--name`、`--queue`、`--connections`（1 到 32）、`--checksum` 和 `--start`。开启 **设置 → 集成 → 允许命令行不经询问直接开始下载** 后，`--start` 会跳过“新建下载”对话框。选项错误时以代码 2 退出。

如果 Downtrail 已在运行，链接会发送给它；否则它会启动并在“新建下载”对话框中显示这些链接。安装程序还会把 Downtrail 添加到资源管理器的 **发送到** 菜单（选择 `.url` 快捷方式或链接列表 → 发送到 → Downtrail）。

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## 更多

- [功能](docs/features.zh-CN.md)：Downtrail 的全部功能，按领域分类
- [开发](docs/development.zh-CN.md)：从源码构建、安装程序、代码结构、打包扩展、性能数据、添加语言、品牌
- [设计指南（PDF，英文）](docs/Downtrail-design-guideline.pdf)：导视系统、图标、颜色、字体和动效

Downtrail 使用 Rust 编写。功能参考了 [AB Download Manager](https://github.com/amir1376/ab-download-manager)，界面为独立设计。界面基于 **egui/eframe**，网络部分使用 **tokio** + **reqwest**（rustls TLS）。

在 0.3.0 版本之前，Downtrail 名为 **ByteRush**；更新后下载列表和设置都会保留。

<p><img src="assets/readme/route.svg" width="100%" alt=""></p>

## 许可证

[MIT](LICENSE)
