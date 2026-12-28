# 开发

[← README](../README.zh-CN.md)

## 构建

```sh
cargo run --release
cargo test
node scripts/check.js   # 全部检查：cargo test 以及扩展和翻译检查
```

使用默认的 MSVC 工具链（已安装 Visual Studio Build Tools）时无需额外配置。使用 `x86_64-pc-windows-gnu` 工具链时，请安装 MinGW-w64（例如 `winget install BrechtSanders.WinLibs.POSIX.MSVCRT`），将 [.cargo/config.example.toml](../.cargo/config.example.toml) 复制为 `.cargo/config.toml` 并填写路径。

应用数据（下载列表、队列、设置）保存在 `%APPDATA%\Downtrail\Downtrail\data\state.json`（便携模式下为 exe 旁的 `data\`）。下载进行时，进度每 15 秒写入旁边的小文件 `progress.json`，无需每次重写全部历史。

### 安装程序

```powershell
winget install JRSoftware.InnoSetup   # 只需一次；需要 Inno Setup 6.7 或更高版本
scripts\build-installer.ps1           # 先构建发布版 exe，再生成 dist\Downtrail-<版本>-setup-x64.exe
```

安装程序（[installer/downtrail.iss](../installer/downtrail.iss)）：

- 默认为当前用户安装，无需管理员权限（`%LOCALAPPDATA%\Programs\Downtrail`），也可选择为所有用户安装到 Program Files；
- 添加带有应用通知 ID 的开始菜单快捷方式（可选桌面快捷方式），让 Windows 通知和任务栏分组正常工作；
- 支持 8 种语言，并跟随 Windows 的浅色或深色模式；
- 在更新或卸载前，请正在运行的 Downtrail 保存并退出；
- 卸载时会询问是否同时删除下载列表和设置（已下载的文件永远不会被删除）。

静默安装：`Downtrail-<版本>-setup-x64.exe /VERYSILENT /CURRENTUSER`。安装程序和便携 zip 都附带 [THIRD-PARTY-LICENSES.txt](../THIRD-PARTY-LICENSES.txt)（可从 设置 → 关于 打开）；依赖变化时用 `python scripts/gen-third-party-licenses.py` 重新生成。安装向导的图片由 `scripts\render-installer-art.ps1` 根据标志生成。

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

<a id="packaging-for-the-stores"></a>
## 为应用商店打包

```powershell
powershell -ExecutionPolicy Bypass -File scripts\package-extension.ps1
```

此命令会在 `dist\` 中生成两个 zip，各自带有对应商店所需的 manifest：

| 文件 | 上传到 | manifest 差异 |
|---|---|---|
| `downtrail-extension-chrome-<版本>.zip` | Chrome 应用商店、Microsoft Edge 加载项 | 仅 `background.service_worker`；移除了 Firefox 专用键 |
| `downtrail-extension-firefox-<版本>.zip` | addons.mozilla.org | `background.scripts`、附加组件 ID、`data_collection_permissions: none` |

每次上传前请提升 `extension/manifest.json` 中的 `version`；商店会拒绝已提交过的版本号。

## 商店资料

[store/](../store) 包含提交所需的全部内容：[商店介绍、权限说明和数据使用回答](../store/listing.md)、[隐私政策](../store/privacy-policy.md)（以及可托管的 [HTML 版本](../store/privacy-policy.html)），以及 `store/assets` 中的图片（五张 1280×800 截图、440×280 和 1400×560 宣传图，以及商店图标）。这些图片由 `scripts\render-store-assets.ps1` 根据 `store/src/*.html` 生成。

<a id="performance"></a>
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
- **增量行：** 列表缓存显示行，只重新读取正在运行或有变化的下载（[src/ui/rows.rs](../src/ui/rows.rs)）；一个全局变更计数器会在没有变化时告知列表，因此再长的历史也不会增加每帧开销。筛选、排序和侧边栏计数只在相关数据变化时重新计算，且只为屏幕上可见的行播放动画。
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

界面文本位于 [locales/](../locales)，每种语言一个 JSON 文件，在构建时嵌入。添加一种语言：

1. 将 `locales/en.json` 复制为 `locales/<代码>.json` 并翻译其中的值。保留所有 `{占位符}`。
2. 在 [src/i18n.rs](../src/i18n.rs) 的 `Language` 中添加一个变体（`ALL`、`native_name`、`source` 和 `detect`）。
3. 运行 `cargo test`。如果有键缺失、多余、为空，或占位符与英文不同，测试会失败。

中文和日文使用 Windows 自带字体（微软雅黑、Yu Gothic）作为后备字体，因此这些文字的文件名在任何界面语言下都能正常显示。

## 品牌

标志是一支快速下落的下载箭头，带有速度线，落在托盘上，配色为紫 → 蓝 → 青的渐变（`#8B5CFF → #5B7CFF → #17C3F2`）。

- 源文件：[assets/icon.svg](../assets/icon.svg)
- 应用内静止时显示图标原图，下载时切换为矢量绘制（[src/ui/widgets.rs](../src/ui/widgets.rs) `paint_logo`），速度线向下流动。下载期间，标志和文字标识后方会出现“曲速星空”：星星从箭头飞出，速度越快飞得越快，连接越多星星越多。
- 文字标识为文字颜色的 “Down” 加强调色的 “trail”，因此会跟随设置中选择的强调色；品牌渐变只出现在标志上。
- 界面其余部分保持简洁：侧边栏图标为单色（强调色标示当前选中项），颜色只用于表示状态：进度、活动指示点、状态徽章。
- 默认强调色为 “Downtrail” 靛蓝（`#6270FF`）。

修改 SVG 后，重新生成所有图标（窗口、`.exe`、扩展）：

```sh
cargo run --example gen_icons --features icons
```
