# v0.2.2 开发方案

更新：2026-12-31。**v0.2.2** 已正式发布，预设修订保持 `6`。进展与验收见[台账](ledger.md)。

## 阶段目标与原则

- **目标**：修复 `v0.2.1` 实机使用中暴露的交互、反馈与渲染缺陷，推广消除同类前端页面抖动与暗色提示框失调问题，并清理不符合“最低兼容基线为 `v0.2.0` 正式版”的历史兼容代码与命名残留。
- **不变红线**：保留两页窄窗、Catppuccin Mocha Mauve 紫色系、Windows Mica / Linux KWin 系统装饰、固定上游增强组件（`uosc 5.13.0`、`thumbfast`、`LXGW WenKai Screen 1.530`）、四项选中即保存、原生 WinGet/Pacman 交互与安全事务边界；前端设计及修改前必须先调取 `https://mantine.dev/llms.txt` 按索引按需查阅组件用法；文案简洁直白、严禁使用中点连字符（`·`）。
- **预设修订号**：如本版不改动生成的 `mpv.conf` / `input.conf` / Lua 预设语义，`PRESET_REVISION` 保持 `6` 不变。

---

## 分批改造计划

### 批次 1：用户反馈缺陷与同类前端/交互问题修复（B1–B7）

| # | 级别 | 位置 | 问题根因 | 最小修复与验证 |
| --- | --- | --- | --- | --- |
| **B1** | **P1** | `src/app-updates.tsx:L102`、`src/style.css` | 更新弹窗将 `update.notes`（Markdown 源码，如 `# MpvKit v0.2.1`、`- ...`、`**...**`、`` `...` ``）直接放入 `<pre>` 原样输出，无法正常渲染 Markdown 格式。 | 实现极简纯 React 受控 Markdown 渲染组件（仅支持标题 `#`/`##`、无序列表 `- `、段落、行内 `` `code` `` 与 `**bold**`，零新增第三方依赖、零 `dangerouslySetInnerHTML` XSS 风险），并补前端单测与离线预览断言。 |
| **B2** | **P1** | `src-tauri/src/tasks.rs:L231-L253`、`src-tauri/src/platform/windows_mpv.rs`、`src/App.tsx:L346-L353`、`src/i18n.ts` | 在 Windows 上执行 MPV 更新时，若本机已是最新版，WinGet 返回官方退出码 `-1978335189`（`0x8A15002B` = `APPINSTALLER_CLI_ERROR_UPDATE_NOT_APPLICABLE`，输出 `No available upgrade found...`）。后端仅以 `exit_code == Some(0)` 判成功，将其误判为失败；前端随之渲染大片暗橘红 `Alert`、写着“未完成 / 退出码：-1978335189”并显示“重新准备”按钮，给用户强烈的报错心理暗示。 | 1) 在后端识别 `action == "upgrade"` 时 WinGet 退出码 `-1978335189`（`0x8A15002B`，及 `action == "install"` 时已装最新版等标准无变更码）为“已是最新 / 无需更新”的正常完成态（区分于真实失败，如通过 `Stage` 状态枚举或字段表达）；2) 前端以柔和中性/成功态展示“MPV 已是最新版本，无需更新”，不显示“未完成”、错误退出码或“重新准备”按钮；3) 补充 Rust 单测与离线预览场景。 |
| **B3** | **P1** | `src/App.tsx:L251, L281, L292-L293, L320` | **页面下沉闪烁（全页布局抖动）**：1) [App.tsx:L320](../../src/App.tsx#L320) 存在 `{busy && !preview && !progress && <Text role="status" mb="md">处理中…</Text>}`。在设置页点“设置默认应用”、“打开日志文件夹”、“Leovikii”，或在配置页点“打开配置目录”时，均走 `run()` 置 `busy=true` 且 `preview=null`，导致标题栏下方瞬间插入再移除 ~38px 文本，整页卡片猛地下沉再弹回；2) 这些瞬间完成的外部打开操作走全局 `run()` 还会把整页按钮瞬间灰显禁用再恢复，叠加视觉闪烁。 | 1) 移除导致页面顶栏下推的流式占位 `<Text>{t("working")}</Text>`（真正耗时的操作已有 `ActionModal` 内 `TaskProgress` 承载）；2) 外部打开类动作（打开默认应用、打开日志文件夹、打开仓库、打开配置目录）与全局排他事务锁 `run()` 解耦，改用独立轻量调用（失败仍走错误上报与提示），彻底消除点击按钮整页下沉与全页按钮闪烁禁用。 |
| **B4** | **P1** | `src/app-updates.tsx:L28, L80` | **同类前端布局跳动（推广发现）**：点击设置页“检查更新”时，`setResult(null)` 先清空 `status` `Badge`（行高塌陷），检查完成后再重新插入 `Badge`（行高撑开），每次检查都会让下方“接收预览版更新”与底部按钮上下跳动。 | 检查中直接将 `status` 展示为 `正在检查…`（保持 `Badge` 槽位稳定不消失），或在 `SettingRow` 内平滑保留状态位，消除点击“检查更新”时的纵向跳动。 |
| **B5** | **P1** | `src/style.css`、`src/App.tsx:L252`（暗色模式语义 `Alert`/`Badge`/危险色） | **暗色语义色沉重失调（由 B2 截图暴露）**：`v0.2.1` 仅覆写了暗色 `brand-light` 与 `gray-light`，全站 `Alert` 和状态 `Badge` 用到的 `orange`/`red`/`green`/`yellow` 仍走 Mantine 9 默认 `darken(color[9], 0.5)` 沉重实底配刺眼白字；设置页 MPV“卸载”按钮硬编码 `dark ? "red.3" : "red.8"` 与全站红色语义脱节。 | 在 `html:root[data-mantine-color-scheme='dark']` 下统一覆写 `orange`/`red`/`green`/`yellow` 的 `-light` / `-light-hover` / `-light-color` 为 Catppuccin Mocha 半透明柔和表面（14% 透明底 + Peach `#FAB387` / Red `#F38BA8` / Green `#A6E3A1` / Yellow `#F9E2AF` 文字，高对比仍回退 `Canvas`/`CanvasText`）；MPV“卸载”按钮统一改用 `color="red"`；补充离线预览计算样式断言。 |
| **B6** | **P1** | `src/App.tsx:L68-L75, L292-L293`、`src/style.css:L35, L75` | **暗色 `Checkbox` 对勾对比度仅 2.03:1 及次级控件配色不统一**：1) Mantine 9 `Checkbox` 调 `getContrastColor()` 未传 `colorScheme`，始终按浅色 `brand[6]` 算出纯白对勾，在暗色 `#CBA6F7` 亮紫底上几乎不可见（卸载弹窗勾选“同时卸载 MPV”直接中招）；2) 设置页底部“打开日志文件夹”和“Leovikii”未传 `color="gray"`，误用亮紫色文字；3) `.save-bar` 与 `.task-footer` 顶边框用 `--mantine-color-default-border`，与主页面 `--border-subtle` 轻重不统一。 | 1) 在 `createTheme` 中添加 `Checkbox.extend` 暗色覆写 `--checkbox-icon-color: #1E1E2E`（对比度提升至 8.07:1）；2) 底部两个辅助 `Button variant="subtle"` 补齐 `color="gray"`；3) `.save-bar` 与 `.task-footer` 顶边框统一改为 `var(--border-subtle)`。 |
| **B7** | **P2** | `src-tauri/src/platform/windows.rs:L201`、`src-tauri/src/platform/linux.rs`、`src/App.tsx` | **默认应用设置路径繁琐（可行性研究已定案）**：1) Windows 10/11 受 `UserChoice` 加密哈希与内核驱动 `UCPD.sys` 保护，严禁采用逆向哈希或绕过驱动的静默修改方案；但本机已实测 `shinchiro.mpv` 在 `HKLM\SOFTWARE\RegisteredApplications` 规范注册了 `MPV Player`，当前仅打开 `ms-settings:defaultapps` 需用户手动搜索；2) Arch/CachyOS KDE 遵循 FreeDesktop MIME 规范（`~/.config/mimeapps.list`），支持标准用户级命令 `xdg-mime default mpv.desktop ...` 一键关联常见视频格式（免 `pkexec` 提权）。 | 1) **Windows**：升级 `open_default_apps`，探测 `HKLM/HKCU\SOFTWARE\RegisteredApplications` 存在 `MPV Player` 时直接打开官方 URI `ms-settings:defaultapps?registeredAppMachine=MPV%20Player`（或 `registeredAppUser`），一步直达 MPV 专属默认应用页（Win11 顶部提供原生“设为默认值”按钮），未查到或低版本回退 `ms-settings:defaultapps`；2) **Arch Linux / KDE**：支持经预览与一次确认后调用 `xdg-mime default mpv.desktop <常见视频 MIME 白名单>` 一键设为默认视频播放器（不误改音频/图片），并保留 `kcmshell6 kcm_componentchooser` 作为打开系统设置入口。 |

---

### B7 补充决议（方案 A）

- 配置页固定底栏左侧显示默认播放器控件，右侧保留安装或保存等操作。设置页去掉重复入口。底栏仅放操作控件，移除常驻“已保存”等文字，保存结果留在弹窗，未保存草稿关窗提醒不变。未安装 MPV 时隐藏，未关联显示“设为默认播放器”，部分关联显示“部分格式已关联”，全部关联显示绿色对勾和“已是默认播放器”，检测失败显示“默认应用设置”。启动、操作后和窗口获焦时刷新，查询不阻塞页面。
- 两端核对 MP4、MKV、WebM、AVI、MOV、MPEG 六类视频。Windows 按有效关联查询可执行文件，只打开官方设置。KDE 显示现有默认应用，确认时复核快照，调用固定 xdg-mime 后逐项验证。保留系统设置入口和既有 xdg-utils 依赖，不触碰音频、图片或开发者真实默认值。
- 验收覆盖五种状态、窄窗与放大、取消、过期、部分失败和获焦刷新。

### 批次 2：不符合规范的历史兼容代码清理与前端结构整理（K1–K3）

> 依据 [AGENTS.md](../../AGENTS.md) 第 1 节：从 **v0.2.0 正式版**（`fb7079f`，预设修订 `5`）起支持升级与配置迁移，更早的测试版（Alpha/Beta/RC）不再维护专用兼容逻辑或升级回归。

| # | 级别 | 位置 | 问题描述 | 建议处理 |
| --- | --- | --- | --- | --- |
| **K1** | P2 | `src-tauri/src/config.rs:L52-L68`、`src-tauri/src/deploy.rs:L148-L149`、`src-tauri/src/setup.rs:L166-L167`、`src/types.ts`、`src/App.tsx:L261`、`src/i18n.ts:L99`、`docs/preview/preview.jsx:L122`、`AGENTS.md` | 核对 `v0.2.0` 正式版（`fb7079f`）落盘 Schema 确认两处 `v0.2.0` 前测试版专用兼容：1) `Settings` 中 `hdr`/`autoplay`（含 `autoplay_default()`）/`when_finished` 的 3 处 `#[serde(default)]`（`v0.2.0` `schemaVersion: 4` 已必写全部字段）；2) `install.json` 中 `preset_revision: Option<u32>` 衍生的前端 `"unknown"` / `presetUnapplied`（“可重新应用配置”）分支与 `preset-unapplied` 预览场景（`v0.2.0` 完整安装后已必写 `presetRevision: 5`）。 | 1) 移除 `Settings` 的 3 处 `#[serde(default)]` 与 `autoplay_default()`（缺字段按 `settings_invalid` 明确拒绝并保留原文件）；2) 推荐采用**选项 A**：底层 `Option<u32>` 仅表示“尚未装配置”，已装配置却缺 `presetRevision` 直接归入 `outdated`，移除前端 `"unknown"`、`presetUnapplied` 文案及 `preset-unapplied` 预览场景并同步收紧 `AGENTS.md`（已确认选项 A）。 |
| **K2** | P2 | `scripts/native-v016.test.mjs`、`scripts/test-linux-ui.mjs:L9, L17`、`src-tauri/src/linux_tests/`、`scripts/release.test.mjs:L52, L211`、`src-tauri/src/updates.rs:L673-L694`、`src-tauri/src/updates/download_tests.rs:L16, L42` | 历史测试版命名与旧版本样例残留：`native-v016.test.mjs`、`v018`、`mpvkit-beta1-ui-`、`RC.1 menu evidence`、`0.1.0`、`0.2.0-rc.1`、`0.2.0-alpha.3` 等。 | 清理测试与脚本中的 `v016`/`v018`/`beta1`/`RC.1` 字样，并将版本样例改为 `0.2.2+`（同步 `package.json` 与 `AGENTS.md`）；`download_tests.rs` 使用一次性测试密钥重签非可执行夹具，验证 `0.2.2 → 0.2.3`。 |
| **K3** | P2 | `src/App.tsx:L292-L293, L317-L318` | 4 处大段内联 SVG 路径（设置齿轮、返回箭头、日志文件夹、GitHub）直接写在 `App.tsx` JSX 中，影响主文件可读性。 | 将图标抽取为 `src/shared.tsx` 中极简纯函数组件或常量，精简 `App.tsx`。 |

> **明确保留（非旧版兼容，严禁误删）**：
> - `updates.rs:L130-L132` 与 `scripts/release.mjs:L12-L16` 的 `-alpha.`/`-beta.`/`-rc.` 通用 SemVer 预发布解析（面向未来预览版更新）；
> - Linux `~/.mpv` 与 Windows `portable_config` 探测及歧义阻断（MPV 播放器自身原生搜索目录规则）；
> - Windows 非 Mica 标题栏色回退（Win10 / 省电模式 / 远程桌面 / 关闭透明效果兜底）；
> - `packaging/windows/installer.nsi:L310` 上游 TODO 注释与 `docs/v0.1.0/evidence/*.json`（机器核验依据）。

---

### 批次 3：CI/CD 提速、本地测试简化与 Workflow 依赖更新（CI1–CI5、T1–T2）

| # | 类别 | 位置 | 问题描述 | 优化与验证方案 |
| --- | --- | --- | --- | --- |
| **CI1** | PR CI | `.github/workflows/ci.yml:L92`、`scripts/ci-changes.mjs` | 1) `ci.yml` 硬编码 `if ($version -ne '0.2.1') { exit 0 }`，升版 `0.2.2` 会静默跳过 Windows 安装器验收；2) 常规小改 PR 也全量编译 Release NSIS（+8–12 分钟）；3) `docs/assets/**` 未纳入纯文档放行。 | 去除硬编码版本；在 `ci-changes.mjs` 放行 `docs/assets/**` 并增加 `installer` 变更标记：常规 PR 仅跑 `clippy + cargo test + 7 场景轻量 NSIS 页面探针`，候选包固定校验并分别从 0.2.0、0.2.1 两个正式版升级。仅改动安装器/打包/更新器/版本文件时才编 Release NSIS 跑候选包真装验收。 |
| **CI2** | 缓存 | `.github/workflows/ci.yml`、`.github/workflows/release.yml` | 整目录缓存 `src-tauri/target` 并用 `${{ github.sha }}` 做 key，导致每次提交上传 2GB+ 冗余构建物并挤爆 10GB 缓存配额；Windows `rust` job 缺少 pnpm 缓存且重复 `npm install --global pnpm`。 | 改用 `Swatinem/rust-cache`（固定 `v2.9.3` / `d1527c8f67ef9af357290475d4af4b0fab8f12e0`）自动清理过期增量产物；补齐 pnpm 缓存或改用 `corepack`。 |
| **CI3** | Arch 提速 | `.github/workflows/ci.yml`、`.github/workflows/release.yml` | Arch 容器每次从零 `pacman -Syu` + 下载 `rustup 1.101.0`（耗时 ~2–3 分钟）。 | 缓存 `~/.rustup/toolchains` 与 `/var/cache/pacman/pkg`（并评估后续在 GHCR 维护预装依赖的 `arch-builder` 镜像）。 |
| **CI4** | Release | `.github/workflows/release.yml:L122, L161-L259` | 1) 硬编码 `needs.prepare.outputs.tag == 'v0.2.1'` 会导致 `0.2.2` 跳过生产签名安装器验收；2) `package`（仅 5 秒）与 `publish` 拆成两个 Ubuntu runner 串行白耗 ~1 分钟；3) Release 阶段重复跑 debug `clippy`/`fmt`。 | 去除版本硬编码（对所有 `main` 正式发布生效）；合并 `package` 与 `publish` 为单 job（保留重试复用参数）；复用 `rust-cache` 并精简 Release 重复 debug 静态检查。 |
| **CI5** | Workflow 依赖 | `.github/workflows/ci.yml`、`.github/workflows/release.yml` | 2026-12-31 实时核查 5 个现有 Action：`checkout v7.0.1`、`cache v6.1.0`、`upload-artifact v7.0.2`、`download-artifact v8.0.2` 均为最新；`setup-node` 已有新版 `v7.2.0`。 | 将 `actions/setup-node` 从 `v7.1.0` 升级并固定至 `v7.2.0`（`8fccf151e3ba8038c300f83b40c8fd1e94f9c5ce`）；新增 `Swatinem/rust-cache` 固定 `v2.9.3`（`d1527c8f67ef9af357290475d4af4b0fab8f12e0`）。 |
| **T1** | 本地门禁 | `package.json`、`AGENTS.md` | 本地提交前需手动粘贴运行 9–10 条独立命令，流程繁琐。 | 在 `package.json` 新增 `pnpm check:fast`（前端 + Node 单测 + 离线预览）与 `pnpm check`（完整提交前门禁），一键执行并更新 `AGENTS.md`。 |
| **T2** | E2E 分层 | `package.json`、`scripts/native-v016.test.mjs` | 104 KB 单文件 E2E 串行执行耗时较长；4 组 Python 合规脚本无需每次日常改动重跑。 | 补充 `test:e2e:ui` / `test:e2e:playback` 定向入口；明确 4 组 Python 来源核验脚本仅在改动固定上游组件或 `resources/licenses/*` 时运行。 |

---

### 发布准备与授权范围

- 升版 `package.json`、`src-tauri/tauri.conf.json`、`src-tauri/Cargo.toml`、`packaging/arch/PKGBUILD`、`docs/preview/preview.jsx` 至 `0.2.2`。
- 新建英文 `docs/v0.2.2/notes.md`，移除旧 `docs/v0.2.1/notes.md`（保留在原标签），同步用户向 `README.md`。
- 经 [PR #25](https://github.com/Leovikii/mpvkit/pull/25) 合并至 `main`，已完成正式发布与六项公开资产核验，既有正式版标签保持不变。

## 验证门禁与接手顺序

- 按[测试职责与选取原则](../../AGENTS.md#测试职责与选取原则)选择与改动相关的集成用例。代码改动须通过[全局规范](../../AGENTS.md#4-开发测试与验收入口)中的常规提交前检查、离线预览（含暗色 `Alert` 计算样式与更新日志 Markdown 渲染检查）及适用的双端原生与 WSL Arch 门槛。历史扩展测试记录不构成后续版本的上游回归要求。
- 后续 agent 接手：先读本方案、[台账](ledger.md)与[全局规范](../../AGENTS.md)，核对 `git status` 与授权范围后逐批实施，并在[台账](ledger.md)记录实测命令与结果。
