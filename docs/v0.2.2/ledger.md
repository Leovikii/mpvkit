# v0.2.2 台账（基线、审计、兼容与验收）

更新：2026-12-31。`v0.2.1` 已发布并关闭，当前处于 **v0.2.2** 开发初期（已完成本轮全面审计与问题建档），源码与公开正式版仍为 `v0.2.1`（预设修订 `6`），尚未改动业务代码或版本号。历史完整发布记录留存于 git tag `v0.2.1` 与 `v0.2.0`。

---

## 一、起点基线：`v0.2.1`

- **公开版本**：[v0.2.1 正式版](https://github.com/Leovikii/mpvkit/releases/tag/v0.2.1)（预设修订 `6`，2026-12-31 发布，双端 CI、六项公开资产核验与 S1–S8 收口均已通过）。
- **最低支持兼容基线**：`v0.2.0` 正式版（`fb7079f`，预设修订 `5`）。

---

## 二、v0.2.2 审计与问题台账

### 批次 1：用户反馈缺陷与同类前端/交互问题（B1–B6）

| # | 类别 | 主题 | 涉及文件 | 状态 |
| --- | --- | --- | --- | --- |
| B1 | 视觉/功能（P1） | 更新弹窗用 `<pre>` 直出更新日志 Markdown 源码，改用极简纯 React 受控 Markdown 子集渲染器 | `src/app-updates.tsx`、`src/style.css`、前端单测、`docs/preview/` | 待实施（用户反馈 #1） |
| B2 | 交互/后端（P1） | WinGet 无可用更新返回 `-1978335189`（`0x8A15002B`）被误判为失败并弹暗橘红报错框+“重新准备”；识别为“已是最新”正常完成态 | `src-tauri/src/tasks.rs`、`windows_mpv.rs`、`src/App.tsx`、`src/i18n.ts` | 待实施（用户反馈 #2，截图已复核） |
| B3 | 交互/前端（P1） | 点击设置页/配置页非弹窗按钮触发顶部流式 `处理中…` 占位与全局 `busy`，导致整页下沉闪烁且全页按钮瞬时灰显 | `src/App.tsx`、`docs/preview/` | 待实施（用户反馈 #3，代码已定位） |
| B4 | 交互/前端（P1） | 点击“检查更新”先清空再插入 `status` `Badge` 导致设置页下方元素纵向跳动（B3 推广发现） | `src/app-updates.tsx`、`docs/preview/` | 待实施（推广审计发现） |
| B5 | 视觉（P1） | 暗色语义 `Alert`/`Badge`（`orange`/`red`/`green`/`yellow`）覆写为 Catppuccin Mocha 半透明柔和表面；MPV“卸载”按钮去除硬编码色阶改用 `color="red"` | `src/style.css`、`src/App.tsx`、`docs/preview/` | 待实施（截图与源码复核） |
| B6 | 视觉/无障碍（P1） | 修复暗色 `Checkbox` 白勾配 `#CBA6F7` 对比度仅 2.03:1（覆写 `#1E1E2E`）；底部日志/仓库按钮补 `color="gray"`；统一 `.save-bar`/`.task-footer` 边框为 `--border-subtle` | `src/App.tsx`、`src/style.css`、`docs/preview/` | 待实施（Mantine 源码复核） |

### 批次 2：历史兼容代码清理与结构整理（K1–K3）

| # | 类别 | 主题 | 涉及文件 | 状态 |
| --- | --- | --- | --- | --- |
| K1 | 兼容清理（P2） | 清理 `Settings` 非必要 `#[serde(default)]`（v0.2.0 正式版前字段兼容）；裁定 `preset_revision: Option<u32>` 缺失兜底是否保留 | `src-tauri/src/config.rs`、`deploy.rs`、`setup.rs` | 待确认并实施 |
| K2 | 命名清理（P2） | 清理脚本与测试中的历史测试版字样（`v016`/`beta1`/`RC.1`/`v018` 等）；保留面向未来预览版的通用 SemVer 解析 | `scripts/*`、`src-tauri/src/linux_tests/*` | 待实施 |
| K3 | 结构整理（P2） | 将 `App.tsx` 中 4 处大段内联 SVG 抽离至 `src/shared.tsx` | `src/App.tsx`、`src/shared.tsx` | 待实施 |

### 发布收尾

| # | 类别 | 主题 | 涉及文件 | 状态 |
| --- | --- | --- | --- | --- |
| R1 | 发布 | 升版 `0.2.2`、新建 `docs/v0.2.2/notes.md`、移除 `docs/v0.2.1/notes.md`、更新 `README.md` 并完成双端 CI 与公开资产核验 | 版本文件、`docs/v0.2.2/notes.md`、`README.md` | 待实施 |

### 2026-12-31 问题复核记录

- **B2（WinGet 无更新误报）**：用户实机截图显示点击 MPV“更新”后，弹窗以暗橘红 `Alert` 呈现 `MPV 核心 / 未完成 / 退出码：-1978335189`，详情输出 `No available upgrade found. No newer package versions are available from the configured sources.`，底部呈现“重新准备”按钮。`-1978335189` 即 `0x8A15002B`（`APPINSTALLER_CLI_ERROR_UPDATE_NOT_APPLICABLE`）。
- **B3（设置页点击按钮整页下沉闪烁）**：定位至 [src/App.tsx:L320](../../src/App.tsx#L320) `{busy && !preview && !progress && <Text role="status" mb="md">{t("working")}</Text>}`，所有不弹窗但走 `run()` 的操作（设置默认应用、打开日志文件夹、打开仓库、打开配置目录）都会瞬间插删该行导致全页下沉弹回。

---

## 三、本版验证与设备/隔离系统验收矩阵

> 不把 `v0.2.1` 的历史测试当作 `v0.2.2` 通过；下表随本版实际实施与复验逐项更新。

| 类别 | 范围与验证边界 | 状态 |
| --- | --- | --- |
| 常规门禁与单测 | `pnpm build`、`pnpm test:frontend`、Node 脚本单测、依赖许可 `--check`（Windows/Linux）、`cargo fmt/clippy/test`、离线预览构建与全矩阵检查 | 待实施后验证 |
| 专项前端与交互回归 | 更新日志 Markdown 渲染、WinGet `0x8A15002B` 无更新友好提示、点击设置/配置页按钮零布局下沉与按钮不闪烁、暗色 `Alert` 与暗色 `Checkbox` 对比度计算样式断言 | 待补充并验证 |
| WSL Arch Linux 验收 | WSL Arch 全量构建、Rust/Lua 回归、`makepkg`、`namcap` 与真实 `pacman -U` 安装/重装/卸载（满足 Linux 发布门槛） | 待实施后验证 |
| Linux 物理机 KDE Wayland | 真实 KDE KWin SSD、`ext_background_effect_v1` 模糊、`mpvkit-window.lua` 物理拖动/多屏 DPI、真实 Polkit 图形授权弹窗与硬件 Vulkan/HDR | 已知边界（无物理机，不阻断发布） |
| Windows 真实安装与更新 | Windows CI 单测、NSIS 页面探针、签名包首装/重装/跨版本升级（含 `0.2.1 → 0.2.2`）与卸载 | 待实施后验证 |
| 硬件 HDR 与无障碍 | 真实 HDR 显示器/系统 HDR 输出矩阵、双端屏幕阅读器与键盘辅助技术完整走查 | 待设备验收 |

---

## 四、来源政策与合规门槛

- **项目许可与原则**：`GPL-3.0-or-later`（见 [COPYING.md](../../COPYING.md)）；仅从固定上游按版本/提交/SHA-256 直取组件，系统 MPV 由 WinGet / Pacman 维护，不随 MpvKit 分发。
- **固定增强组件**：`uosc 5.13.0`（`d124c2c930d69446448022851373e00ae592390d`）、`thumbfast`（`3b02f84d6f1fd2fd94110357e06b989883420a8c`，MPL-2.0）、`LXGW WenKai Screen 1.530`（OFL-1.1）。
- **未完成审阅项（`releaseReady=false`）**：`uosc_textures.ttf` 完整逐字形许可映射、`uosc` Go helper（`ziggy`）完整链接适用与可重建性审阅尚未闭环；MpvKit 安装包不分发组件本体。
- **随仓保留的机器核验依据（脚本硬编码引用，不得删除）**：[go-notice-excerpts.json](../v0.1.0/evidence/2026-10-20-go-notice-excerpts.json)、[scroll-bar-license.json](../v0.1.0/evidence/2026-10-20-scroll-bar-license.json)、[uosc-go-toolchain.json](../v0.1.0/evidence/2026-10-20-uosc-go-toolchain.json)、[uosc-source-archives.json](../v0.1.0/evidence/2026-10-20-uosc-source-archives.json)。

---

## 五、当前未检查范围

- 本次仅关闭 `v0.2.1`、打开 `v0.2.2` 开发阶段并完成全面审计建档，尚未修改任何业务源码、锁文件或运行构建/测试门禁。
