# 当前开发基线：v0.2.0-rc.1

更新：2026-12-07。本文描述当前源码（`v0.2.0-rc.1`，标签 `c0a43f1`，预设修订 `4`）的实际行为；v0.2.0 正式版的分批改造与缺陷追踪见[开发方案](v0.2.0/plan.md)与[台账](v0.2.0/ledger.md)。

## 界面与任务流

- **单实例与两页**：GUI 采用官方单实例插件唤回现有窗口；`--core-command` 与 `--save-playback` 在初始化前独立分派。默认配置页，右上角设置、左上返回，无侧栏；初始 560×760、最小 480×600，保留 `fade-up` 切页与组件动效（`respectReducedMotion`）。主配置页仅提供画质选择（安装前可编辑，草稿跨页保留，关窗提示放弃）；“播放增强”直接列出 `uosc`、`thumbfast`、字幕字体的名称、用途、已装版本与状态；高级区保留配置目录打开、修改时间、重新应用配置及来源折叠。
- **安装、保存与卸载**：预览只读本地文件与内置组件摘要，不触发下载；确认后缺失核心先调原生包管理器并复核真实退出再部署配置，核心失败/取消不继续。健康组件跳过，普通保存不重装组件。旧修订显示“预设已更新”，未完整记录显示“可重新应用配置”，点击后才确认差异并按当前页面选择覆盖预设（保留未知内容与续播）。一键卸载确认后删除整个已展示的配置根（默认不勾“同时卸载 MPV”），核心卸载失败不阻断配置清理。
- **外观与设置**：主题与语言默认跟随系统，应用强调色固定 `#A84BD6`；Windows 使用 DWM Mica，Linux 使用 KWin 服务端装饰与 Wayland `ext_background_effect_v1` 模糊（高对比/无能力时实色）。设置页含语言、明暗、紧凑 MPV 管理菜单（安装/更新/设置默认应用/独立卸载）、应用更新（就绪 3 秒后检查一次，可切换接收预览版）、打开日志文件夹与仓库按钮。

## 核心、事务与日志

- **原生包管理器**：Windows 固定 WinGet `shinchiro.mpv`（`--winget` 源），Linux 固定 `/usr/bin/mpv` 与 `pacman`（`-S --needed -- mpv` / `-R -- mpv`，经 Konsole + `pkexec`）。`--core-command` 仅返回退出码和最多 16 KiB 输出尾部，不持久保存终端全文。
- **安全事务与锁**：`.mpvkit/` 存放 `owner.json`、`install.json`（含 `presetRevision`）、`settings.json`、`pending.json` 及当前事务 `staging/` / `recovery/`；不保留历史备份。稳定文件锁按配置根绝对路径摘要建于同级目录，完整卸载不删除持有中的锁，安装/保存/卸载/播放期 helper 共用。
- **脱敏日志**：位于应用数据根 `logs/`，仅记白名单字段与错误码；每条上限 8 KiB、单文件 1 MiB、共 4 MiB 轮转并清理超过 7 天的固定日志，工作线程写入且失败不阻断主操作。

## 播放器与 uosc 行为

- **默认配置**：默认均衡、HDR Auto、音量 ±10、位置续播、LXGW WenKai Screen、`autofit=75%x75%`、`auto-window-resize=no`；`autocreate-playlist=filter` + `directory-mode=ignore` 同目录自然排序，`keep-open=no`（可于菜单改 `yes`）；`sub-auto=exact` 并追加 `sub/subs/subtitle/subtitles`（Linux 补常见大小写）；`alang/slang` 默认 汉语→日语→英语→西班牙语，可手改保留。已删除截图。
- **动态菜单与共用保存**：右键与“更多”共用同一 Lua 数据树，常用 6 项置顶，经 uosc 公开 `open-menu`/`update-menu` 渲染原生 `active` 并核对实际属性（profile 浮点用相对 `1e-6` 容差，外部修改只刷新不写盘）。画质、HDR、自动连播、播完后选中即应用并由 Lua FIFO 队列调 `--save-playback` 顺序持久化（复用代际/修订/摘要/锁与回滚，同值无差异不写盘）；管理器保存/修复/重新应用保留磁盘上最新三项菜单选择。安装/完整重新应用时写入对应单语言菜单文本，切语言不自动重写。
- **uosc 控件与窗口脚本**：`uosc 5.13.0` 原文部署，无外观 bridge；左侧上一集/播放暂停/下一集（`has_playlist` 判 ≥2 项时同时显示），右侧播放列表、字幕、音轨（`has_audio`）、信息（`display-stats-toggle`）、更多、全屏；倍速只在共用菜单；视频区单击忽略、双击全屏。`scripts/mpvkit-window.lua` 仅在 Linux 部署，首个视频唯一落屏后等待 0.5 秒稳定期并复核后仅重设一次 `autofit`（发生显式尺寸、全屏/最大化/最小化、用户缩放、切集或跨屏则取消）。

## 原生目录与启动边界

| 数据 | Windows | Linux |
| --- | --- | --- |
| 系统核心 | WinGet 登记及已知 Program Files 位置 | `/usr/bin/mpv` |
| 应用偏好 | `%LOCALAPPDATA%/io.github.mpvkit/mpvkit.json` | `$XDG_DATA_HOME/io.github.mpvkit/mpvkit.json`（回退 `~/.local/share`） |
| MPV 配置根 | `MPV_HOME` → 相邻 `portable_config` → `%APPDATA%/mpv` | `MPV_HOME` → `XDG_CONFIG_HOME/mpv` 或 `~/.config/mpv`（回退 `~/.mpv`） |
| 播放期 helper | `scripts/mpvkit.lua` 内嵌管理器绝对路径 | 同左（系统包固定 `/usr/bin/mpvkit`） |

- 仅探测已知本地位置；相对路径、符号链接、Windows 重解析点、多处核心或多目录歧义均阻断（不自动合并/迁移）。
- Windows 使用用户级 NSIS（直进 `%LOCALAPPDATA%\Programs\MpvKit`，普通安装成功显式完成页并默认勾选启动，updater/静默保持原路径）；Arch 安装到 `/usr/bin/mpvkit` 并随包部署 `io.github.mpvkit.desktop` 与图标。
- 应用更新：双端复用官方 updater 下载验签与 `SHA256SUMS`/API 摘要核对；Windows 交由官方 NSIS 重启，Linux 先核对 `/usr/bin/mpvkit` 归属 `mpvkit-bin` 及 `pacman -Up` 事务，再通过 `pkexec pacman -U` 安装并请求重启。Debug 仅在显式 `MPVKIT_TEST_MODE=1` + 合法绝对 `MPVKIT_TEST_ROOT` 下启用隔离覆写。

## 源码导航

| 模块 | 首要文件 |
| --- | --- |
| 前端 UI / 更新 / 文案 | `src/App.tsx`、`src/app-updates.tsx`、`src/i18n.ts`、`src/types.ts`、`src/brand.ts`、`docs/preview/` |
| 命令与操作编排 | `src-tauri/src/commands.rs`、`tasks.rs`、`setup.rs`、`removal.rs` |
| 配置与播放偏好 | `src-tauri/src/config.rs`、`config/portable.rs`、`config/menu.rs`、`preferences.rs`、`resources/` |
| 组件下载与安全事务 | `src-tauri/src/components.rs`、`deploy.rs` |
| 平台路径、核心与外观 | `src-tauri/src/platform/`（`windows*.rs`、`linux*.rs`、`appearance.rs`、`blur.rs`、`desktop.rs`） |
| 更新、日志与探测 | `src-tauri/src/updates.rs`、`logging.rs`、`native_core.rs`、`mpv.rs` |
