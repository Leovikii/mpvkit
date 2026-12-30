# v0.2.1 台账（基线、审计、依赖与验收）

更新：2026-12-30。源码已升至 `0.2.1`，预设修订 `6`。本地开发与测试记录见下文，公开正式版仍为 `v0.2.0`。

---

## 一、起点基线：`v0.2.0`（`fb7079f`）

- **公开版本**：[v0.2.0 正式版](https://github.com/Leovikii/mpvkit/releases/tag/v0.2.0)（[PR #23](https://github.com/Leovikii/mpvkit/pull/23)，预设修订 `5`，2026-12-09 发布）。双端生产签名、匿名六项公开资产摘要与跨版本升级均已通过复验；`v0.2.0-rc.1` 标签仍固定 `c0a43f1`。

---

## 二、v0.2.1 审计与改造台账

### 批次 1：核心修复、后端性能与代码简化

| # | 类别 | 主题 | 涉及文件 | 状态 |
| --- | --- | --- | --- | --- |
| A1 | P1 | `sub-auto=exact` → `sub-auto=fuzzy`，`PRESET_REVISION` `5 → 6`，补 MPV 外挂字幕自动发现回归 | `config.rs`、`linux_tests.rs`、`sample-config.js`、`AGENTS.md`、回归测试 | 已实施，双端真实 MPV 通过 |
| A2 | P1 | `tasks::execute` 持应用级锁改用 `deploy::lock_target`，避免应用数据根生成 `owner.json` | `src-tauri/src/tasks.rs` | 已实施 |
| A6 | P2 | `preview_core`、`desktop_environment`、`open_default_apps`、`open_repository` 后台执行阻塞查询，GTK 留在主线程 | `commands.rs`、`platform/linux_desktop.rs` | 已实施 |
| P1 | 性能 | `setup::status` 路径探测去重 + 仅界面刷新时缓存字体 SHA-256 按 `(path, len, mtime)` 进程内缓存 | `src-tauri/src/setup.rs` | 已实施 |
| P2 | 性能 | 合并 `preview_configuration` 与 `preview_settings` 为单次预览 IPC，每次保存、安装及重新应用各生成一次，前后各核对一次指纹 | `src/App.tsx`、`commands.rs`、`setup.rs`、`portable.rs` | 已实施 |
| P3 | 性能 | `planned_files` 改 `OnceLock` 缓存；`selected_payloads` 复用 `reqwest::blocking::Client` | `src-tauri/src/components.rs` | 已实施 |
| P4 | 性能 | `preferences::save` 复用已读 `State`/`manifest`，移除冗余 `deploy::status` | `src-tauri/src/preferences.rs` | 已实施 |
| C4 | 清理 | 移除 `editable()` 的 `strip_prefix("")` 遗留包装；`profile_keys` 改为零分配 `contains_key` | `src-tauri/src/config/portable.rs` | 已实施 |
| C5 | 简化 | 抽取 `lock()` 与 `blocking()` helper 收口 `commands.rs` 样板 | `src-tauri/src/commands.rs` | 已实施 |
| C6 | 去重 | 合并 `mpv::inspect` 与 `inspect_managed` 重复探测逻辑；选项校验去前缀零分配 | `src-tauri/src/mpv.rs` | 已实施 |

### 批次 2：前端缺陷修复、组件复用与视觉美化

| # | 类别 | 主题 | 涉及文件 | 状态 |
| --- | --- | --- | --- | --- |
| A3 | P1 | 统一所有弹窗 `radius={8}` 与 `centered`，补齐退出/任务弹窗 6 个 `Button` 的 `type="button"` | `src/App.tsx` | 已实施 |
| A4 | P1 | 3 秒自动更新检查在 `blocked` 期间不自动强弹 Modal，避免关闭任务弹窗后突兀弹出 | `src/app-updates.tsx` | 已实施 |
| A5 | P1 | 任务弹窗 `winget_missing` 点击“获取应用安装程序”不经 `run()` 清空错误状态 | `src/App.tsx` | 已实施 |
| A7 | P2 | 任务/更新弹窗仅在 `busy`/`running` 时禁用右上角关闭按钮，完成与错误态保持可用 | `src/App.tsx`、`src/app-updates.tsx` | 已实施 |
| P5 | 性能 | 消除 `JSON.stringify(draft) !== savedDraft` 每次渲染重复计算 | `src/App.tsx` | 已实施 |
| C1 | 复用 | 抽取共享 `SettingRow` 组件供配置页、设置页与更新行共用 | `src/App.tsx`、`src/app-updates.tsx`、新共享组件 | 已实施 |
| C2 | 复用 | 抽取共享 `ActionModal` 组件，统一任务与更新弹窗结构并删除 `.update-dialog-*` 平行 CSS | `src/App.tsx`、`src/app-updates.tsx`、`src/style.css` | 已实施 |
| C3 | 清理 | `style.css` 合并重复选择器并集中声明语义 CSS 变量 | `src/style.css` | 已实施 |
| C7 | 整理 | `i18n.ts` 按模块整理键值并收紧 `errorKey()` 精确匹配 | `src/i18n.ts` | 已实施 |
| V1–V5 | 视觉 | 宽窗居中、Mica/Blur 半透明 Fluent 卡片与底栏层次、修复暗色 `pre` 代码块、播放增强状态 `Badge`、统一弹窗排版并同步离线预览 | `src/App.tsx`、`src/app-updates.tsx`、`src/style.css`、`docs/preview/` | 已实施 |
| V6 | 配色 | 换用 Catppuccin Mocha Mauve 紫色系（暗色 `#CBA6F7` / 浅色 `#8839EF` + `autoContrast`） | `src/brand.ts`、`src/App.tsx` | 已实施 |
| V7 | 文案与排版 | 清除全部 6 处 `·` 点连字符，改用标题/`Badge`/图标/`Group` 结构化呈现，并精简 `i18n.ts` 冗长注释文本 | `src/App.tsx`、`src/app-updates.tsx`、`src/i18n.ts` | 已实施 |

### 批次 3：依赖全量升级与发布收尾

| # | 类别 | 主题 | 涉及文件 | 状态 |
| --- | --- | --- | --- | --- |
| D1 | 工具链 | Rust `1.98.1 → 1.101.0` 及 CI 固定工具链核对 | `rust-toolchain.toml`、`Cargo.toml`、`.github/workflows/*`、`AGENTS.md` | 已实施 |
| D2 | Tauri | `tauri 2.13.1`、`tauri-build 2.8.1`、`tauri-plugin-updater 2.14.1`、`tauri-plugin-single-instance 2.5.x`、`@tauri-apps/api 2.13.0`、`@tauri-apps/cli 2.13.1` + **重核 `installer.nsi` 上游模板** | `package.json`、`Cargo.toml`、`packaging/windows/installer.nsi` | 已实施 |
| D3 | 前端 | `@mantine/core` & `@mantine/hooks 9.9.3`、`vite 8.4.6`、`playwright 1.66.1`、`typescript 7.1.2`（有冲突则记录回退） | `package.json`、`pnpm-lock.yaml` | 已实施 |
| D4 | 后端 | `zip 9.10.1`、`sha2 0.11.3` 及其他 Rust crate 尽可能升级至最新稳定版（有冲突则记录回退）+ 双端 `collect-app-notices.mjs` 刷新 | `src-tauri/Cargo.toml`、`Cargo.lock`、`resources/app-dependency-inventory*.json` | 已实施 |
| R1 | 发布 | 升版 `0.2.1`、新建 `docs/v0.2.1/notes.md`、删 `docs/v0.2.0/notes.md`、更新 `README.md` 并完成双端 CI 与公开资产核验 | 版本文件、[英文说明](notes.md)、`README.md` | 本地升版完成，远端待发布 |

### 2026-12-30 二次审计与设计收口项（S1–S8）

| # | 类别 | 主题 | 涉及文件 | 状态 |
| --- | --- | --- | --- | --- |
| S1 | 视觉 | 统一全站 `Badge` 语义、布局与样式：`radius="sm"` + `fw={500}`，当前版本号一律 `color="gray"` 放标题同行右侧（`thumbfast` 来源截短或放 `code`），MPV 状态改 `Badge` | `src/App.tsx`、`src/app-updates.tsx` | 已实施，本地验收通过 |
| S2 | 视觉 | 更新弹窗组标题改为 `fw={600}`，移除 `.update-notes` 与 `pre` 重复的边框声明 | `src/app-updates.tsx`、`src/style.css` | 已实施，本地验收通过 |
| S3 | 性能 | 15 秒外观轮询分离语言与主题探测，避免 Linux 后台每 15 秒重复派生 `kreadconfig6` | `src/App.tsx`、`src-tauri/src/commands.rs` | 已实施，本地验收通过 |
| S4 | 文案 | 进一步收短 `overwriteHint`/`wingetFailure`/`uninstallCoreHint`/`manualConfig` 等偏长提示语 | `src/i18n.ts` | 已实施，本地验收通过 |
| S5 | 视觉（P1） | 覆写暗色 `--mantine-color-brand-light*`（半透明 Mocha Mauve）与 `--mantine-color-gray-light*`（半透明灰），修复 Mantine 9 默认黑底白字问题 | `src/style.css` | 已实施，本地验收通过 |
| S6 | 视觉（P1） | 右上角设置按钮改为带标准圆滑齿轮 SVG 的轻量“设置”按钮，返回箭头同步标准 SVG | `src/App.tsx`、`docs/preview/` | 已实施，本地验收通过 |
| S7 | 交互（P1） | 移除 MPV `Menu` 下拉，改为直接并列“更新 / 默认应用 / 卸载”按钮；整理底部日志与 GitHub 入口对齐 | `src/App.tsx`、`src/style.css`、`docs/preview/` | 已实施，本地验收通过 |
| S8 | 交互（P1） | 简化交互步骤：MPV 安装/更新跳过空确认直拉终端；保存预览默认折叠全文；Windows 应用更新合并为一次确认（Linux 保留 `pacman -Up` 预览） | `src/App.tsx`、`src/app-updates.tsx`、`docs/preview/`、`scripts/native-v016.test.mjs` | 已实施，本地验收通过 |

### 问题 A1 实测复现记录（2026-12-30）

- **复现环境**：Windows 本机 `C:/Program Files/MPV Player/mpv.exe`，生效配置 `%APPDATA%/mpv/mpv.conf`（MpvKit 生成，`sub-auto=exact`）。
- **复现样本**：含 13 集 MKV（无内封字幕）及同目录同名带后缀字幕（`*.JPSC.ass`、`*.JPTC.ass`）的常规番剧目录。
- **对比结果**：当前配置（`sub-auto=exact`）13 集 0 字幕加载；仅追加 `--sub-auto=fuzzy` 后 13 集均自动加载并默认选中 `--sid=1 'JPSC.ass' (ass) [external]` 及 `--sid=2 'JPTC.ass' (ass) [external]`。

---

## 三、本版验证与设备/隔离系统验收矩阵

> 不把 `v0.2.0` 的历史测试当作 `v0.2.1` 通过；下表随本版实际实施与复验逐项更新。

| 类别 | 范围与验证边界 | 状态 |
| --- | --- | --- |
| 常规门禁与单测 | `pnpm build`、`pnpm test:frontend`、Node 脚本单测、依赖许可 `--check`（Windows/Linux）、`cargo fmt/clippy/test`、离线预览构建与全矩阵检查 | 双端通过 |
| MPV 外挂字幕自动发现回归 | 默认生成配置下验证带语言/版本后缀（如 `.JPSC.ass` / `.JPTC.ass`）外挂字幕自动加载 | 双端通过 |
| 依赖升级冲突记录 | 记录 `typescript 7` / `zip 9` / `sha2 0.11` / Tauri `2.13.1` 与 `installer.nsi` 模板比对结果 | 已核对，见第五节 |
| WSL Arch Linux 验收 | WSL Arch 全量构建、Rust/Lua 回归、`makepkg`、`namcap` 与真实 `pacman -U` 安装/重装/卸载（满足 Linux 发布门槛） | 已通过，含 WSLg 软件 Vulkan |
| Linux 物理机 KDE Wayland | 真实 KDE KWin SSD、`ext_background_effect_v1` 模糊、`mpvkit-window.lua` 物理拖动/多屏 DPI、真实 Polkit 图形授权弹窗与硬件 Vulkan/HDR | 已知边界（无物理机，不阻断发布） |
| Windows 真实安装与更新 | Windows CI 单测、NSIS 页面探针、签名包首装/重装/跨版本升级（含 `0.2.0 → 0.2.1`）与卸载 | 本地 NSIS 构建、页面探针通过，托管 runner 真装待 CI |
| 硬件 HDR 与无障碍 | 真实 HDR 显示器/系统 HDR 输出矩阵、双端屏幕阅读器与键盘辅助技术完整走查 | 待设备验收 |

---

## 四、来源政策与合规门槛

- **项目许可与原则**：`GPL-3.0-or-later`（见 [COPYING.md](../../COPYING.md)）；仅从固定上游按版本/提交/SHA-256 直取组件，系统 MPV 由 WinGet / Pacman 维护，不随 MpvKit 分发。
- **固定增强组件（本版不做更新）**：`uosc 5.13.0`（`d124c2c930d69446448022851373e00ae592390d`）、`thumbfast`（`3b02f84d6f1fd2fd94110357e06b989883420a8c`，MPL-2.0）、`LXGW WenKai Screen 1.530`（OFL-1.1）。2026-12-30 实时核对 GitHub：`uosc` 与字体无新发布，`thumbfast` 仅领先 1 个注释拼写提交（`330d25f`），决定保持不变。
- **未完成审阅项（`releaseReady=false`）**：`uosc_textures.ttf` 完整逐字形许可映射、`uosc` Go helper（`ziggy`）完整链接适用与可重建性审阅尚未闭环；MpvKit 安装包不分发组件本体。
- **随仓保留的机器核验依据（脚本硬编码引用，不得删除）**：[go-notice-excerpts.json](../v0.1.0/evidence/2026-10-20-go-notice-excerpts.json)、[scroll-bar-license.json](../v0.1.0/evidence/2026-10-20-scroll-bar-license.json)、[uosc-go-toolchain.json](../v0.1.0/evidence/2026-10-20-uosc-go-toolchain.json)、[uosc-source-archives.json](../v0.1.0/evidence/2026-10-20-uosc-source-archives.json)。

---

## 五、实施与验收记录

### 已确认的方案调整

- 保存、安装与重新应用均用生成的同一份配置制作预览和部署计划。普通保存使用一次 `preview_settings`。原独立只读预览 IPC 在后续 K1 中移除。刷新界面仅缓存一份字体摘要，安装、保存、持锁验证和安装后的检查均重新读取文件。同长度且时间戳未变的外部替换可能延迟反映在界面。
- WSLg 复现 GTK 在后台线程读取设置时触发断言。语言和 Portal D-Bus 查询留在后台，GTK 设置改由 GLib 主上下文读取，主题应用复用查询结果。普通和高对比 WebKit 复测通过。
- Windows 原生测试将旧的修订 4 基准改为 5 → 6，验证普通保存保留 `exact`、取消和过期不抬升修订、重应用恢复 `fuzzy`、修订 7 不提示降级，后续补齐了写入保护。更新模拟版本改为高于当前版本的 0.2.2-rc.2。
- 保留原 FFmpeg 白名单，另核验 [WinGet Gyan.FFmpeg.Essentials 9.1](https://github.com/microsoft/winget-pkgs/blob/master/manifests/g/Gyan/FFmpeg/Essentials/9.1/Gyan.FFmpeg.Essentials.installer.yaml)。ZIP SHA-256 为 `b9bbbb3acece000cbeec994f856649354e52c773807841e78908374b24d658fd`，EXE 为 `ed8f66cb877087a96f5bbb40a2944f0e764f2ad8870d5cb647360d912e62bc07`，仅生成合成测试媒体。

### 依赖、工具与安装器

- 双端 Rust 1.101.0、Node 24.24.0、pnpm 11.29.1。Mantine 9.9.3、Vite 8.4.6、TypeScript 7.1.2、Playwright 1.66.1、React 19.3.1。pnpm 为确切锁定的两个 Mantine 9.9.3 包生成了最短发布年龄例外。
- Tauri 2.13.1、tauri-build 2.8.1、updater 2.14.1、single-instance 2.5.5、JS API 2.13.0。更新测试改用签名内真实版本 0.2.0-alpha.2，新增公告版本不符的拒绝用例。zip 9.10.1 显式处理文件名解码错误，sha2 0.11.3 统一输出小写十六进制。GTK 和 gdkwayland-sys 0.19.0、windows-sys 0.101.0、reqwest 0.13.6 均已编译验证。
- 对照 [CLI 2.13.1 上游模板](https://github.com/tauri-apps/tauri/blob/tauri-cli-v2.13.1/crates/tauri-bundler/src/bundle/windows/nsis/installer.nsi) 和 2.12.3，SHA-256 分别为 `e313b8af98f5359f0008aeff78138e3b29e905537d79a30f4c709eaccecf4c10`、`8ae02c66f8adb4a0d15d97f984fbacd2b44262d8a4d03fefaf6177f67f7008e5`。迁移到新插件路径和分拆的 NSIS 页面，保留固定目录、原地重装、完成页及静默更新重启。CI 以 GitHub API 所列摘要固定上一正式版 0.2.0。
- 重新核对 selectors、tauri-plugin、libappindicator-sys 许可来源，双端重新收集。Windows 314 包 557 份材料，Linux 384 包 671 份材料，`missingMaterials` 均为空。生成的许可文本保留上游行尾空格，`git diff --check` 仅在两份生成文本中报告 32 行。

### 实测命令

- 双端执行 `pnpm install --frozen-lockfile`、`pnpm build`、`pnpm test:frontend`、release 与 ci-changes Node 测试，共 21 项通过。`node scripts/collect-app-notices.mjs --check` 和 `--linux --check` 通过。Vite 提示主 JS 约 534 kB，未增加拆包策略。
- 按 [工程手册](../../AGENTS.md#4-开发测试与验收入口) 执行 fmt、严格 Clippy、锁定 Rust 单测及 Tauri debug 构建。Windows 64 项、Arch 71 项通过，常规套件各另有 6 项按环境忽略。另跑 `discovers_external_subtitles_with_suffixes -- --ignored`，双端实测加载三条后缀字幕并排除其他影片字幕。
- `node docs/preview/build.mjs` 和 `node docs/preview/check.mjs` 通过，覆盖双语、明暗、高对比、200% 字号、480/560/720 窄窗和 1040 居中、任务期间更新、商店链接与错误弹窗。两项无配置 Lua 策略通过。
- Arch 在临时隔离根执行四组 Python 合规测试（16 项）、桌面文件校验、`test-single-instance.py`、两个 `arch_wayland_*` 实播回归、常规和 `GTK_THEME=HighContrast` 的 `test-linux-ui.mjs`。使用 WSLg 与 lavapipe，播放 helper 指向独立构建的 debug 可执行文件。
- Arch 打包使用 `node scripts/release.mjs arch`，运行 namcap、`packaged_metadata_matches_pacman`、`scripts/test-arch-package.sh`。另在该临时 Arch 系统中执行 Pacman 首装、`-Qoq /usr/bin/mpvkit`、重装及卸载。Debug 与 release 均通过。namcap 无错误，警告包含未剥离符号、动态加载器、隐式依赖和运行时调用的 xdg-utils、polkit、konsole。

- Windows `pnpm test:e2e` 最终整套 13/13 通过，含 52 个真实 MPV 轨道用例。WinGet 使用模拟进程，未改动日常播放器配置或系统默认值。测试核心 SHA-256 为 `b35a85247f6fec859d1d8d5db433e36d1a53daddd52d394353658e78ec3c9454`。
- Windows `node scripts/build-windows.mjs` 完成优化构建，`node scripts/test-windows-installer.mjs` 以 NSIS 3.13 和插件 0.6.1 跑通七个页面场景。双端测试包使用同一临时密钥，分别通过 minisign-verify 0.3.2 验签。运行 `node scripts/release.mjs manifest .local/test-release-021`、`node scripts/verify-release.mjs gate` 和 `node scripts/verify-release.mjs .local/test-release-021`，六项本地产物核对通过，临时私钥已清除。
- 本机日志位于 `.local/finalwin.log`、`.local/e2e2.log`、`.local/preview3.log`、`.local/probe2.log` 和 `.local/arch-acceptance/`，均不入库。

### S1–S8 二次验收

- S3、S4 经确认一并实施。定时刷新主题不读取语言，启动和获焦继续读取。Linux 后台刷新 portal，GTK 留在主线程。四组双语提示保留覆盖范围、备份、授权和影响说明。
- S1、S2、S5–S7 在 Edge 和 Chromium 跑通离线预览。另从本机 1516 页面实测两页暗色标签。状态为 14% 紫底配 #CBA6F7，版本为 8% 白底配 #C9C9C9。已用计算样式断言防止 Mantine 运行时样式覆盖。覆盖双语、明暗、窄窗、200% 字号与强制颜色。
- S8 验证独立核心安装与更新连点只执行一次，卸载仍确认。配置全文默认折叠，可展开核对原文。Windows 更新分阶段使用独立进度通道，模拟验签失败未进入安装。Linux 保留事务预览和授权确认。
- 两端构建、21 项 JS 测试、许可检查、Rust 格式和 Clippy 通过。Windows Rust 64 项、Arch 71 项通过，两端另跑真实字幕测试及两项 Lua 策略。Windows 原生回归 13/13（含 52 个轨道用例）、NSIS 页面探针 7/7。Arch 16 项 Python 测试、桌面文件、单实例、两项 WSLg 实播、普通与高对比界面通过。使用 debug 可执行文件验证 Arch 包、归属、首装、重装与卸载，namcap 仅有上文所列警告。
- 首轮 Windows 保存测试未展开全文，已修正。Windows 全屏点击曾触发进度条定位，WSLg 早期尺寸检查曾收到 3840 而非 900，错开全屏测试后均通过，未放宽断言。实体桌面、真实在线更新与发布仍按第六节处理。本轮未重做发布签名。
- 本机日志位于 `.local/s8-win2.log`、`.local/s8-e2e2.log`、`.local/s8-preview2.log`、`.local/s5-live.log`、`.local/s8-probe.log` 和 `.local/s8-arch/`。

### 主操作按钮方案 A 验收

- 统一暗色品牌实心按钮的默认底色 #CBA6F7、悬停底色 #DABEFA 和前景 #1E1E2E。按 sRGB 相对亮度计算，对比度从 2.03:1 和 3.23:1 分别提高至 8.07:1 和 9.94:1。
- Edge 与 Chromium 离线检查覆盖一键安装、弹窗安装、下载并安装及浅色回归。另从 1516 预览核对保存配置与确认弹窗，Edge 强制颜色下读取到黑字白底。
- 最终构建双端 21 项 JS、格式、Clippy、许可、真实字幕及两项 Lua 策略通过。Windows Rust 64 项、原生回归 13/13（含 52 个轨道用例）、NSIS 页面探针 7/7 通过。Arch Rust 71 项、16 项 Python、单实例、两项 WSLg 实播、常规和高对比 UI 通过。Arch debug 包完成元数据校验、首装、归属核对、重装与卸载，namcap 无错误。
- 日志见 `.local/buttons-win2.log`、`.local/buttons-e2e2.log`、`.local/buttons-probe.log`、`.local/buttons-preview.log` 和 `.local/buttons-arch/`。本轮未执行发布签名或线上升级。

### 兼容性收口与未来预设写保护

- K1–K2 已移除生产 IPC `preview_configuration` 和测试用 `prepare_draft`。安装前通过 `preview_install` 核对配置差异，普通保存通过 `preview_settings` 返回计划和逐文件详情。指纹仅在后端比对，执行仍复核安装记录和目标文件。
- K3–K4 已删除顶层 `retained`、两层配置计划包装和旧业务卸载模拟。保留逐文件标记与底层事务测试。Linux 实播回归改用实际完整卸载，核对预览含手改、配置根被删除和系统核心未变。
- K5–K7 使用 `preview_recovery` 代替通用维护分派，移除离线夹具旧卸载分支，直接检查已声明的冲突数组。K8–K11 保留，未改 schema、版本或预设修订。
- 旧构建在隔离配置里复现手动重新应用将 7 回写为 6（`.local/k-repro.log`）。现由部署计划生成处拒绝高于当前修订的写入，界面引导更新应用。独立核心操作、明确确认的完整卸载和事务恢复保持可用。
- 原生测试验证 5 → 6 保留用户选择、7 阻止保存/修复/重新应用、确认前替换记录使旧计划失效。Rust 另验证播放菜单写回被拒绝。离线预览新增较新预设场景。删除已撤下的 Mantine 快照目录对应的 CI 免编译特例，非 Markdown 变更执行完整检查。
- 首轮 Windows 双击测试在逐键同步时错过全屏切换，改为点击前同步一次指针并保留双击、全屏与暂停断言。Linux 完整卸载正确拒绝了夹具遗留的 Unix 套接字，已把通信和 uosc 证据移至测试数据根，未放宽删除校验。
- 本轮最终结果：Windows Rust 65 项、Arch 72 项通过，两端另跑真实字幕测试、21 项 JS、构建、许可、格式、Clippy、Lua 和离线预览。Windows 原生回归 13/13，含 52 个真实轨道用例，NSIS 页面探针 7/7。Arch 16 项 Python、桌面文件、单实例、两项 WSLg 实播、普通及高对比 UI 均通过。Arch debug 包通过元数据、归属、首装、重装与卸载，namcap 仅报告既有警告。
- 日志保存在 `.local/k-win2.log`、`.local/k-e2e-final.log`、`.local/k-probe.log`、`.local/k-preview.log` 和 `.local/k-arch/`，均不提交。

### PR #24 安装器探针修正

[首次 CI](https://github.com/Leovikii/mpvkit/actions/runs/52782131917) 已生成 Windows 安装包和签名，但探针仅在 Tauri 缓存目录查找 makensis，遇到系统已安装 NSIS 的运行器时返回 ENOENT。按 Tauri CLI 2.13.1 的查找顺序使用 NSIS_PATH 或系统 PATH，找不到时再查缓存。三种入口各通过本地七项页面探针，保留托管运行器的真装、升级和卸载检查。

## 六、发布前剩余范围

[PR #24](https://github.com/Leovikii/mpvkit/pull/24) 的 Windows 真装与 0.2.0 升级重启以托管 CI 结果为准。正式签名、标签及公开下载以 main 合并后的 Release 工作流与公开资产核验为准。测试签名产物仅用于本地验收。原标签 v0.2.0 与 v0.2.0-rc.1 仍分别为 fb7079f 与 c0a43f1。实体设备和许可审阅边界见上表与第四节。
