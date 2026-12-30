# v0.2.2 开发方案

更新：2026-12-31。`v0.2.1` 已发布并关闭，当前正式打开 **v0.2.2** 开发阶段（源码与公开正式版仍为 `0.2.1`，预设修订 `6`），尚未改动业务代码、版本号或启动发布。进展、缺陷追踪与验收状态见[台账](ledger.md)。

## 阶段目标与原则

- **目标**：修复 `v0.2.1` 实机使用中暴露的交互、反馈与渲染缺陷，推广消除同类前端页面抖动与暗色提示框失调问题，并清理不符合“最低兼容基线为 `v0.2.0` 正式版”的历史兼容代码与命名残留。
- **不变红线**：保留两页窄窗、Catppuccin Mocha Mauve 紫色系、Windows Mica / Linux KWin 系统装饰、固定上游增强组件（`uosc 5.13.0`、`thumbfast`、`LXGW WenKai Screen 1.530`）、四项选中即保存、原生 WinGet/Pacman 交互与安全事务边界；前端设计及修改前必须先调取 `https://mantine.dev/llms.txt` 按索引按需查阅组件用法；文案简洁直白、严禁使用中点连字符（`·`）。
- **预设修订号**：如本版不改动生成的 `mpv.conf` / `input.conf` / Lua 预设语义，`PRESET_REVISION` 保持 `6` 不变。

---

## 分批改造计划

### 批次 1：用户反馈缺陷与同类前端/交互问题修复（B1–B6）

| # | 级别 | 位置 | 问题根因 | 最小修复与验证 |
| --- | --- | --- | --- | --- |
| **B1** | **P1** | `src/app-updates.tsx:L102`、`src/style.css` | 更新弹窗将 `update.notes`（Markdown 源码，如 `# MpvKit v0.2.1`、`- ...`、`**...**`、`` `...` ``）直接放入 `<pre>` 原样输出，无法正常渲染 Markdown 格式。 | 实现极简纯 React 受控 Markdown 渲染组件（仅支持标题 `#`/`##`、无序列表 `- `、段落、行内 `` `code` `` 与 `**bold**`，零新增第三方依赖、零 `dangerouslySetInnerHTML` XSS 风险），并补前端单测与离线预览断言。 |
| **B2** | **P1** | `src-tauri/src/tasks.rs:L231-L253`、`src-tauri/src/platform/windows_mpv.rs`、`src/App.tsx:L346-L353`、`src/i18n.ts` | 在 Windows 上执行 MPV 更新时，若本机已是最新版，WinGet 返回官方退出码 `-1978335189`（`0x8A15002B` = `APPINSTALLER_CLI_ERROR_UPDATE_NOT_APPLICABLE`，输出 `No available upgrade found...`）。后端仅以 `exit_code == Some(0)` 判成功，将其误判为失败；前端随之渲染大片暗橘红 `Alert`、写着“未完成 / 退出码：-1978335189”并显示“重新准备”按钮，给用户强烈的报错心理暗示。 | 1) 在后端识别 `action == "upgrade"` 时 WinGet 退出码 `-1978335189`（`0x8A15002B`，及 `action == "install"` 时已装最新版等标准无变更码）为“已是最新 / 无需更新”的正常完成态（区分于真实失败，如通过 `Stage` 状态枚举或字段表达）；2) 前端以柔和中性/成功态展示“MPV 已是最新版本，无需更新”，不显示“未完成”、错误退出码或“重新准备”按钮；3) 补充 Rust 单测与离线预览场景。 |
| **B3** | **P1** | `src/App.tsx:L251, L281, L292-L293, L320` | **页面下沉闪烁（全页布局抖动）**：1) [App.tsx:L320](../../src/App.tsx#L320) 存在 `{busy && !preview && !progress && <Text role="status" mb="md">处理中…</Text>}`。在设置页点“设置默认应用”、“打开日志文件夹”、“Leovikii”，或在配置页点“打开配置目录”时，均走 `run()` 置 `busy=true` 且 `preview=null`，导致标题栏下方瞬间插入再移除 ~38px 文本，整页卡片猛地下沉再弹回；2) 这些瞬间完成的外部打开操作走全局 `run()` 还会把整页按钮瞬间灰显禁用再恢复，叠加视觉闪烁。 | 1) 移除导致页面顶栏下推的流式占位 `<Text>{t("working")}</Text>`（真正耗时的操作已有 `ActionModal` 内 `TaskProgress` 承载）；2) 外部打开类动作（打开默认应用、打开日志文件夹、打开仓库、打开配置目录）与全局排他事务锁 `run()` 解耦，改用独立轻量调用（失败仍走错误上报与提示），彻底消除点击按钮整页下沉与全页按钮闪烁禁用。 |
| **B4** | **P1** | `src/app-updates.tsx:L28, L80` | **同类前端布局跳动（推广发现）**：点击设置页“检查更新”时，`setResult(null)` 先清空 `status` `Badge`（行高塌陷），检查完成后再重新插入 `Badge`（行高撑开），每次检查都会让下方“接收预览版更新”与底部按钮上下跳动。 | 检查中直接将 `status` 展示为 `正在检查…`（保持 `Badge` 槽位稳定不消失），或在 `SettingRow` 内平滑保留状态位，消除点击“检查更新”时的纵向跳动。 |
| **B5** | **P1** | `src/style.css`、`src/App.tsx:L252`（暗色模式语义 `Alert`/`Badge`/危险色） | **暗色语义色沉重失调（由 B2 截图暴露）**：`v0.2.1` 仅覆写了暗色 `brand-light` 与 `gray-light`，全站 `Alert` 和状态 `Badge` 用到的 `orange`/`red`/`green`/`yellow` 仍走 Mantine 9 默认 `darken(color[9], 0.5)` 沉重实底配刺眼白字；设置页 MPV“卸载”按钮硬编码 `dark ? "red.3" : "red.8"` 与全站红色语义脱节。 | 在 `html:root[data-mantine-color-scheme='dark']` 下统一覆写 `orange`/`red`/`green`/`yellow` 的 `-light` / `-light-hover` / `-light-color` 为 Catppuccin Mocha 半透明柔和表面（14% 透明底 + Peach `#FAB387` / Red `#F38BA8` / Green `#A6E3A1` / Yellow `#F9E2AF` 文字，高对比仍回退 `Canvas`/`CanvasText`）；MPV“卸载”按钮统一改用 `color="red"`；补充离线预览计算样式断言。 |
| **B6** | **P1** | `src/App.tsx:L68-L75, L292-L293`、`src/style.css:L35, L75` | **暗色 `Checkbox` 对勾对比度仅 2.03:1 及次级控件配色不统一**：1) Mantine 9 `Checkbox` 调 `getContrastColor()` 未传 `colorScheme`，始终按浅色 `brand[6]` 算出纯白对勾，在暗色 `#CBA6F7` 亮紫底上几乎不可见（卸载弹窗勾选“同时卸载 MPV”直接中招）；2) 设置页底部“打开日志文件夹”和“Leovikii”未传 `color="gray"`，误用亮紫色文字；3) `.save-bar` 与 `.task-footer` 顶边框用 `--mantine-color-default-border`，与主页面 `--border-subtle` 轻重不统一。 | 1) 在 `createTheme` 中添加 `Checkbox.extend` 暗色覆写 `--checkbox-icon-color: #1E1E2E`（对比度提升至 8.07:1）；2) 底部两个辅助 `Button variant="subtle"` 补齐 `color="gray"`；3) `.save-bar` 与 `.task-footer` 顶边框统一改为 `var(--border-subtle)`。 |

---

### 批次 2：不符合规范的历史兼容代码清理与前端结构整理（K1–K3）

> 依据 [AGENTS.md](../../AGENTS.md) 第 1 节：从 **v0.2.0 正式版**（`fb7079f`，预设修订 `5`）起支持升级与配置迁移，更早的测试版（Alpha/Beta/RC）不再维护专用兼容逻辑或升级回归。

| # | 级别 | 位置 | 问题描述 | 建议处理 |
| --- | --- | --- | --- | --- |
| **K1** | P2 | `src-tauri/src/config.rs:L62-L67`、`src-tauri/src/deploy.rs:L149`、`src-tauri/src/setup.rs` | 1) `Settings` 结构体中 `hdr`、`autoplay`、`when_finished` 带有 `#[serde(default)]` / `autoplay_default`，原为 v0.2.0 测试版字段演进期的兼容逻辑（v0.2.0 正式版 `schemaVersion: 4` 已必写全部字段）；2) `install.json` 中 `preset_revision: Option<u32>` 的 `None` / `"unknown"`（“可重新应用配置”）分支最初为无修订号旧测试版设计（需确认是否继续保留为异常缺失兜底，或按 v0.2.0 最低基线简化）。 | 1) 核实测试夹具后移除 `Settings` 非必要 `#[serde(default)]`；2) 由维护者裁定 `preset_revision: None` 是保留作损坏/手改兜底还是按 v0.2.0 基线收敛。 |
| **K2** | P2 | `scripts/native-v016.test.mjs`、`scripts/test-linux-ui.mjs:L9`、`src-tauri/src/linux_tests/`、`scripts/release.test.mjs`、`src-tauri/src/updates/download_tests.rs` | 历史测试版命名残留：`native-v016.test.mjs`、`mpvkit-beta1-ui-`、`RC.1 menu evidence`、`linux-v018`、`0.2.0-alpha.2` / `0.2.0-rc.1` 等（注意：`updates.rs` 与 `release.mjs` 中通用的 `-alpha.`/`-beta.`/`-rc.` SemVer 预发布解析面向未来预览版，**属于正常功能，保留不动**）。 | 清理日志与临时目录中的历史测试版字样（如 `beta1`/`RC.1`/`v018`），评估是否规范化 `native-v016.test.mjs` 命名并同步 `package.json` 与 `AGENTS.md`。 |
| **K3** | P2 | `src/App.tsx:L292-L293, L317-L318` | 4 处大段内联 SVG 路径（设置齿轮、返回箭头、日志文件夹、GitHub）直接写在 `App.tsx` JSX 中，影响主文件可读性。 | 将图标抽取为 `src/shared.tsx` 中极简纯函数组件或常量，精简 `App.tsx`。 |

---

### 发布收尾（待批次验证通过后）

- 升版 `package.json`、`src-tauri/tauri.conf.json`、`src-tauri/Cargo.toml`、`packaging/arch/PKGBUILD`、`docs/preview/preview.jsx` 至 `0.2.2`。
- 新建英文 `docs/v0.2.2/notes.md`，移除旧 `docs/v0.2.1/notes.md`，同步用户向 `README.md`。
- 经 PR CI → `main` 自动发布与六项匿名核验完成发布，保留全部既有标签（含 `v0.2.1`、`v0.2.0`）。

## 验证门禁与接手顺序

- 代码改动需全量通过[全局规范](../../AGENTS.md#4-开发测试与验收入口)中的常规提交前检查、离线预览（含暗色 `Alert` 计算样式与更新日志 Markdown 渲染检查）及双端原生/WSL Arch 门槛。
- 后续 agent 接手：先读本方案、[台账](ledger.md)与[全局规范](../../AGENTS.md)，核对 `git status` 与授权范围后逐批实施，并在[台账](ledger.md)记录实测命令与结果。
