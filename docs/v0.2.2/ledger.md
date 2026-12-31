# v0.2.2 台账（基线、审计、兼容与验收）

更新：2026-12-31。已发布 [v0.2.2](https://github.com/Leovikii/mpvkit/releases/tag/v0.2.2)，预设修订保持 `6`。

---

## 一、起点基线：`v0.2.1`

- **公开版本**：[v0.2.1 正式版](https://github.com/Leovikii/mpvkit/releases/tag/v0.2.1)（预设修订 `6`，2026-12-31 发布，双端 CI、六项公开资产核验与 S1–S8 收口均已通过）。
- **最低支持兼容基线**：`v0.2.0` 正式版（`fb7079f`，预设修订 `5`）。

---

## 二、v0.2.2 审计与问题台账

### 批次 1：用户反馈缺陷与同类前端/交互问题（B1–B7）

| # | 类别 | 主题 | 涉及文件 | 状态 |
| --- | --- | --- | --- | --- |
| B1 | 视觉/功能（P1） | 更新弹窗用 `<pre>` 直出更新日志 Markdown 源码，改用极简纯 React 受控 Markdown 子集渲染器 | `src/app-updates.tsx`、`src/style.css`、前端单测、`docs/preview/` | 已实施 |
| B2 | 交互/后端（P1） | WinGet 无可用更新返回 `-1978335189`（`0x8A15002B`）被误判为失败并弹暗橘红报错框+“重新准备”；识别为“已是最新”正常完成态 | `src-tauri/src/tasks.rs`、`windows_mpv.rs`、`src/App.tsx`、`src/i18n.ts` | 已实施 |
| B3 | 交互/前端（P1） | 点击设置页/配置页非弹窗按钮触发顶部流式 `处理中…` 占位与全局 `busy`，导致整页下沉闪烁且全页按钮瞬时灰显 | `src/App.tsx`、`docs/preview/` | 已实施 |
| B4 | 交互/前端（P1） | 点击“检查更新”先清空再插入 `status` `Badge` 导致设置页下方元素纵向跳动（B3 推广发现） | `src/app-updates.tsx`、`docs/preview/` | 已实施 |
| B5 | 视觉（P1） | 暗色语义 `Alert`/`Badge`（`orange`/`red`/`green`/`yellow`）覆写为 Catppuccin Mocha 半透明柔和表面；MPV“卸载”按钮去除硬编码色阶改用 `color="red"` | `src/style.css`、`src/App.tsx`、`docs/preview/` | 已实施 |
| B6 | 视觉/无障碍（P1） | 修复暗色 `Checkbox` 白勾配 `#CBA6F7` 对比度仅 2.03:1（覆写 `#1E1E2E`）；底部日志/仓库按钮补 `color="gray"`；统一 `.save-bar`/`.task-footer` 边框为 `--border-subtle` | `src/App.tsx`、`src/style.css`、`docs/preview/` | 已实施 |
| B7 | 交互/平台（P2） | 优化默认应用设置：Windows 探测 `RegisteredApplications` 直达 `ms-settings:defaultapps?registeredAppMachine=MPV%20Player`（严禁绕过 `UCPD.sys`，失败回退总页）；Arch KDE 支持预览确认后 `xdg-mime default mpv.desktop` 关联常见视频 MIME 并保留 `kcmshell6` 入口 | `src-tauri/src/platform/windows.rs`、`linux.rs`、`src/App.tsx` | 已实施方案 A。入口移至配置页底栏左侧，按六种视频的实际关联显示五种状态，设置页移除重复入口 |

### 批次 2：历史兼容代码清理与结构整理（K1–K3）

| # | 类别 | 主题 | 涉及文件 | 状态 |
| --- | --- | --- | --- | --- |
| K1 | 兼容清理（P2） | 退出 `Settings` 3 处 `#[serde(default)]` 与 `autoplay_default()`；按推荐选项 A 退出前端 `"unknown"`/`presetUnapplied` 及 `preset-unapplied` 预览（已装配置缺 `presetRevision` 归入 `outdated`） | `src-tauri/src/config.rs`、`deploy.rs`、`setup.rs`、`src/App.tsx`、`src/i18n.ts`、`docs/preview/preview.jsx`、`AGENTS.md` | 已实施 |
| K2 | 命名清理（P2） | 清理脚本与测试中的历史测试版字样与旧版本样例（`v016`/`v018`/`beta1`/`RC.1`/`0.2.0-rc.1`）；保留面向未来预览版的通用 SemVer 解析 | `scripts/*`、`src-tauri/src/linux_tests/*`、`src-tauri/src/updates*` | 已实施 |
| K3 | 结构整理（P2） | 将 `App.tsx` 中 4 处大段内联 SVG 抽离至 `src/shared.tsx` | `src/App.tsx`、`src/shared.tsx` | 已实施 |

### 批次 3：CI/CD 提速、本地测试简化与 Workflow 依赖更新（CI1–CI5、T1–T2）

| # | 类别 | 主题 | 涉及文件 | 状态 |
| --- | --- | --- | --- | --- |
| CI1 | PR CI | 去除 `ci.yml` `0.2.1` 硬编码；`ci-changes.mjs` 放行 `docs/assets/**` 并分层触发 Windows Release NSIS 验收 | `.github/workflows/ci.yml`、`scripts/ci-changes.mjs`、`ci-changes.test.mjs` | 已实施 |
| CI2 | 缓存 | 切换 `Swatinem/rust-cache@v2.9.3` 替代全量 `target` 缓存；Windows 补齐 pnpm 缓存/`corepack` | `.github/workflows/ci.yml`、`release.yml` | 已实施 |
| CI3 | Arch 提速 | 缓存 Arch `rustup` 工具链与 `/var/cache/pacman/pkg`（并评估 GHCR 预构建镜像） | `.github/workflows/ci.yml`、`release.yml` | 已实施 |
| CI4 | Release | 去除 `release.yml` `v0.2.1` 硬编码；合并 `package` 与 `publish` job；精简 Release 重复 debug 静态检查 | `.github/workflows/release.yml` | 已实施 |
| CI5 | Workflow 依赖 | 升级 `actions/setup-node` 至 `v7.2.0`（`8fccf15...`），固定 `Swatinem/rust-cache@v2.9.3`（`d1527c8...`）；其余 4 个 Action 已确认为最新 | `.github/workflows/ci.yml`、`release.yml` | 已实施 |
| T1 | 本地门禁 | 新增 `pnpm check:fast` 与 `pnpm check` 一键本地门禁脚本 | `package.json`、`AGENTS.md` | 已实施 |
| T2 | E2E 分层 | 补充 `test:e2e:ui` / `test:e2e:playback` 定向入口，明确 Python 合规脚本按组件/许可变更触发 | `package.json`、`AGENTS.md` | 已实施 |

### 发布收尾

| # | 类别 | 主题 | 涉及文件 | 状态 |
| --- | --- | --- | --- | --- |
| R1 | 发布 | 升版 `0.2.2`、新建 `docs/v0.2.2/notes.md`、移除 `docs/v0.2.1/notes.md`、更新 `README.md` 并完成双端 CI 与公开资产核验 | 版本文件、`docs/v0.2.2/notes.md`、`README.md` | 已发布，六项公开资产验证通过 |

### 2026-12-31 问题复核记录

- **B2（WinGet 无更新误报）**：用户实机截图显示点击 MPV“更新”后，弹窗以暗橘红 `Alert` 呈现 `MPV 核心 / 未完成 / 退出码：-1978335189`，详情输出 `No available upgrade found. No newer package versions are available from the configured sources.`，底部呈现“重新准备”按钮。`-1978335189` 即 `0x8A15002B`（`APPINSTALLER_CLI_ERROR_UPDATE_NOT_APPLICABLE`）。
- **B3（设置页点击按钮整页下沉闪烁）**：定位至 [src/App.tsx:L320](../../src/App.tsx#L320) `{busy && !preview && !progress && <Text role="status" mb="md">{t("working")}</Text>}`，所有不弹窗但走 `run()` 的操作（设置默认应用、打开日志文件夹、打开仓库、打开配置目录）都会瞬间插删该行导致全页下沉弹回。
- **B7（默认应用可行性核验）**：本机 Windows 注册表实测 `HKLM:\SOFTWARE\RegisteredApplications` 已由 `shinchiro.mpv` 规范登记 `MPV Player -> SOFTWARE\Clients\Media\MPV Player\Capabilities`，支持 Windows 11 官方直达 URI `ms-settings:defaultapps?registeredAppMachine=MPV%20Player`。

---

## 三、本版项目验收记录

> 以下是本版实测记录。后续验收遵循[测试职责与选取原则](../../AGENTS.md#测试职责与选取原则)，只追踪 MpvKit 应负责的行为。

| 类别 | 范围与验证边界 | 状态 |
| --- | --- | --- |
| 常规门禁与单测 | `pnpm build`、`pnpm test:frontend`、Node 脚本单测、依赖许可 `--check`（Windows/Linux）、`cargo fmt/clippy/test`、离线预览构建与全矩阵检查 | 两端通过 |
| 专项前端与交互回归 | 更新日志 Markdown 渲染、WinGet `0x8A15002B` 无更新友好提示、点击设置/配置页按钮零布局下沉与按钮不闪烁、暗色 `Alert` 与暗色 `Checkbox` 对比度计算样式断言 | Edge 与 Chromium 通过 |
| WSL Arch Linux 验收 | WSL Arch 全量构建、Rust/Lua 回归、`makepkg`、`namcap` 与真实 `pacman -U` 安装/重装/卸载（满足 Linux 发布门槛） | 打包、单实例、安装与卸载通过，图形复测见下文 |
| Windows 真实安装与更新 | Windows CI 单测、NSIS 页面探针、签名包首装/重装/跨版本升级（含 `0.2.0 → 0.2.2`、`0.2.1 → 0.2.2`）与卸载 | 本地探针与托管 CI 真装均通过 |
| 应用无障碍 | MpvKit 界面的键盘操作、焦点、强制颜色和屏幕阅读器支持 | 已检查部分键盘与强制颜色场景，双端屏幕阅读器完整走查未覆盖 |

---

## 四、来源政策与合规门槛

- **项目许可与原则**：`GPL-3.0-or-later`（见 [COPYING.md](../../COPYING.md)）；仅从固定上游按版本/提交/SHA-256 直取组件，系统 MPV 由 WinGet / Pacman 维护，不随 MpvKit 分发。
- **固定增强组件**：`uosc 5.13.0`（`d124c2c930d69446448022851373e00ae592390d`）、`thumbfast`（`3b02f84d6f1fd2fd94110357e06b989883420a8c`，MPL-2.0）、`LXGW WenKai Screen 1.530`（OFL-1.1）。
- **未完成审阅项（`releaseReady=false`）**：`uosc_textures.ttf` 完整逐字形许可映射、`uosc` Go helper（`ziggy`）完整链接适用与可重建性审阅尚未闭环；MpvKit 安装包不分发组件本体。
- **随仓保留的机器核验依据（脚本硬编码引用，不得删除）**：[go-notice-excerpts.json](../v0.1.0/evidence/2026-10-20-go-notice-excerpts.json)、[scroll-bar-license.json](../v0.1.0/evidence/2026-10-20-scroll-bar-license.json)、[uosc-go-toolchain.json](../v0.1.0/evidence/2026-10-20-uosc-go-toolchain.json)、[uosc-source-archives.json](../v0.1.0/evidence/2026-10-20-uosc-source-archives.json)。

---

## 五、本版实施与验收记录

- B1–B6 与 K3。按 Mantine 索引查阅组件文档与本地 9.9.3 类型。React 文本节点渲染受限 Markdown，HTML 和链接语法保留为文本。WinGet 仅在复核到 MPV 时接受无更新码，另将安装动作的已安装码单独提示。外部链接及目录不占事务锁，检查更新保留状态空间。单测覆盖文本转义，离线预览检查按钮位置、暗色语义表面、复选框、双语、窄窗、200% 字号、强制颜色与减少动效。
- B7。默认播放器移至底栏左侧，设置页移除旧入口，底栏不常驻显示“已保存”。Windows 用 AssocQueryStringW 核对当前关联，根据系统构建和注册项选择官方 URI。KDE 复用现有一次性预览与执行入口，校验 mimeapps.list 摘要、有效关联及期限。XDG 临时根在通用及 KDE 6 环境下通过真实 xdg-mime 验收，覆盖过期拒绝和保留音频与图片。开发机默认播放器和注册表未修改。
- K1–K2。缺必要设置字段返回 settings_invalid 并保持原文件字节。缺修订号的已装配置归为过期，保留预设 5 → 6 及 7 防降级。原生用例改为 scripts/native.test.mjs。用一次性测试密钥重签纯文本夹具，插件下载验证 0.2.2 → 0.2.3 和错误版本拒绝，未使用生产密钥。
- CI1–CI5。已核实 setup-node 与 rust-cache 上游 SHA，轻量探针插件固定下载包 SHA-256。两份工作流通过 actionlint 1.7.12。合并打包发布任务后保留 publish-assets、两条重试路径、生产公钥验签及发布门禁。Arch 先复用包缓存和工具链，保留完整系统升级。暂不维护 GHCR 镜像，避免引入额外构建、更新与镜像发布权限。实际缓存提速需多次同类运行评估。
- T1–T2。Windows 和 WSL Arch 的 pnpm check 均通过，含前端 3 项、Node 20 项、双端离线预览、应用依赖许可、fmt、clippy、Rust 常规测试（Windows 69 项，Linux 74 项）和真实 MPV 字幕发现。两项 Lua 策略通过。两端应用依赖清单仅更新输入摘要与版本标题，未新增依赖。固定上游与 resources/licenses 未变，按 T2 不重跑四组 Python 来源检查。
- Windows 调用 pnpm tauri build --debug --no-bundle 后，pnpm test:e2e 全部 13 项通过，含 52 组真实 MPV 轨道用例与 WinGet 无更新隔离模拟。node scripts/test-windows-installer.mjs 七场景通过。
- Arch 使用临时根与固定工具链，desktop-file-validate、test-single-instance.py、普通及 GTK_THEME=HighContrast 下的 test-linux-ui.mjs、软件 Vulkan 安装播放卸载均通过。使用 debug 可执行文件制作包，namcap 无错误，有未剥离符号、间接依赖等警告。packaged_metadata_matches_pacman、test-arch-package.sh、pacman -U 首装、pacman -Qoq /usr/bin/mpvkit、重装与 pacman -R 卸载均通过。
- 删除常驻保存提示后，Windows 分层复测 UI 8 项和播放 5 项全部通过。WSLg 扩展窗口与渲染矩阵首次通过，底栏调整后复测在 uosc.rs 的暂停按钮点击等待处出现一次超时。随后同一构建使用两个全新隔离根连续通过（38.54 秒、39.03 秒），未放宽断言。此项为历史扩展测试，后续不据此要求复测上游控件或硬件呈现。

## 六、托管验收与正式发布

- [PR #25](https://github.com/Leovikii/mpvkit/pull/25) 的实现提交 `3535510` 已通过 [Checks 52959684125](https://github.com/Leovikii/mpvkit/actions/runs/52959684125)。变更分类、前端、双端 Rust、汇总 CI 均成功。最终提交 `a58ab84` 的 [CI](https://github.com/Leovikii/mpvkit/actions/runs/52961423634) 也已通过。
- [Windows](https://github.com/Leovikii/mpvkit/actions/runs/52959684125/job/163969456779) 通过 69 项 Rust 测试、NSIS 页面探针、一次性签名安装包首装、完成页启动、重装、卸载。日志分别确认从 0.2.0、0.2.1 升级后仅重启一次。另在本机只读核对六种格式的 Windows 关联查询均成功，覆盖部分关联情形。未操作真实默认应用选择界面。
- [Arch](https://github.com/Leovikii/mpvkit/actions/runs/52959684125/job/163969456636) 通过 74 项 Rust 测试、包元数据、隔离安装、重装、资源检查及卸载。WSL 另以测试公钥构建优化版，重复包元数据、namcap、隔离及真实 Pacman 验收均通过，保留上述 namcap 警告。
- Vite 构建成功，主脚本压缩后约 502 kB（gzip 154 kB），超过默认 500 kB 提示线，保留提示。手动重试路径仅做工作流静态检查与发布脚本单测。
- [Release](https://github.com/Leovikii/mpvkit/actions/runs/52964650703) 于 2026-12-31 12:42 UTC 发布，标签 `v0.2.2` 指向合并提交 `89e914d`。生产签名安装包通过两条升级重启路径。匿名下载六项资产后，GitHub 摘要、SHA256SUMS、latest.json 及双端生产公钥验签均通过。
