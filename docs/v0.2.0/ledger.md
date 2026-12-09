# v0.2.0 台账（基线、缺陷、合规与验收）

更新：2026-12-09。正式版 `v0.2.0` 已发布，预设修订 5。发布标签指向 `main` 合并提交 `fb7079f`，公开资产与双端生产签名已复验。[PR #23](https://github.com/Leovikii/mpvkit/pull/23) · [正式版](https://github.com/Leovikii/mpvkit/releases/tag/v0.2.0)

## v0.2.0 正式版发布证据

- `909813e` 的 PR CI 通过。`main` 合并后运行 Release，Windows 62 项 Rust 测试、七项 NSIS 页面探针、生产签名包首装、重装、rc.1 跨版本升级、重启与卸载通过。Arch 69 项 Rust 测试、包元数据和隔离 Pacman 安装、重装与卸载通过。[PR CI](https://github.com/Leovikii/mpvkit/actions/runs/48271688666) · [Release](https://github.com/Leovikii/mpvkit/actions/runs/48272712145)
- 2026-12-09 17:51（香港时间）公开发布。匿名 GitHub API 返回最新稳定版 `v0.2.0`，`draft=false`、`prerelease=false`。六个公开下载的大小和 SHA-256 与 GitHub 摘要一致，`latest.json` 与 `SHA256SUMS` 通过仓库校验。Windows 与 Arch 安装资产均通过独立 Minisign 验签，`v0.2.0-rc.1` 仍指向 `c0a43f1`。

| 公开资产 | 字节 | SHA-256 |
| --- | ---: | --- |
| `latest.json` | 2147 | `aee4dfb92035f62badc1860a6192070fbbf1a628b1b2566239a668d32eb3dea4` |
| `MpvKit_0.2.0_x64-setup.exe` | 4155442 | `17c22fdfab547b43c412892a59451c416707e50bb5ad277433c1e1a622c4bc9e` |
| `MpvKit_0.2.0_x64-setup.exe.sig` | 436 | `b553161658b8e1ccf7e7a751757cdc889d2b083d970dd9d8abdd3562a6202cef` |
| `mpvkit-bin-0.2.0-1-x86_64.pkg.tar.zst` | 7005747 | `7b10f9606d649f38beca35ede02f3d95aac85c237c91ff3508e1f87cfb3cf437` |
| `mpvkit-bin-0.2.0-1-x86_64.pkg.tar.zst.tauri.sig` | 432 | `a0ba9dd86a8421db4662274dc0098636e1a23ec35fc9a9f5dc50d878f42dbc35` |
| `SHA256SUMS` | 486 | `1a91a46e71fefd446fdb1fc07cc359b92d4d1d9cdfb1a6fb1c13df01beaba9e1` |

---

## 一、已发布基线：`v0.2.0-rc.1`（`c0a43f1`）

- **代码/构建基线**：PR #21 合并 `main`（`c0a43f1`，`dev` 同步至 `5c03d9e`），预设修订 `4`；[Checks 42010614880](https://github.com/Leovikii/mpvkit/actions/runs/42010614880) 与 [Release 42011677102](https://github.com/Leovikii/mpvkit/actions/runs/42011677102) 通过；`draft=false`、`prerelease=true`、`latest=false`；用户对 Windows 测试程序反馈通过。
- **本机与 CI 验证记录**：`pnpm build`、前端单测（2 passed）、`release.test.mjs`（17 passed）、`collect-app-notices.mjs --check`（Windows 331 包 / 587 材料；Linux 410 包 / 717 材料）、Windows Clippy/Rust（59 passed, 5 ignored）、Arch fmt/Clippy/Rust（67 passed, 5 ignored）、`playback-policy.lua` / `window-policy.lua`、NSIS 页面探针（7 场景）、Windows 原生套件 13 项（首轮 11 + 定向复验 4 项及布局/控件单项）及 Arch `-dd/--noscriptlet` 隔离包安装/重装/卸载通过。
- **Arch namcap 复核**：无 Error；`unstripped` 遵循 `PKGBUILD` `!strip/!debug`，其余 `ld-linux`/隐式库/`xdg-utils`/`polkit`/`konsole` 属预期运行期或间接依赖。

| 公开资产（2026-11-05 匿名核验） | 字节 | SHA-256 |
| --- | ---: | --- |
| `latest.json` | 1980 | `953d422a26ef25c916c266eb92656bc756641953a27270672972fa4c74ce5e3b` |
| `MpvKit_0.2.0-rc.1_x64-setup.exe` | 4165029 | `fd61ac7aa6eec297a934e976cc674a7f6ffeec93a40205b6c836b03b94e9c2f7` |
| `MpvKit_0.2.0-rc.1_x64-setup.exe.sig` | 448 | `a2332ab7589dd0554110ce5f1310f30aae9da2239b10b01ef91cc78a381f7d55` |
| `mpvkit-bin-0.2.0rc1-1-x86_64.pkg.tar.zst` | 7015320 | `f0985c447a3b744cc4874513cd60afebdf61a75e496909776bf5a6a306b9c00f` |
| `mpvkit-bin-0.2.0rc1-1-x86_64.pkg.tar.zst.tauri.sig` | 436 | `6875413f43aca7059c59c414eb5e552687da259dc42754c7cbb814a0462ac40b` |
| `SHA256SUMS` | 502 | `93f6e3ebc2b480a1c8f2671e25ba6aff39800e7c243056d7db5f30d0ce450000` |

---

## 二、v0.2.0 审计缺陷与清理台账（#1–#21）

| # | 级别 | 主题 | 涉及文件 | 状态 |
| --- | --- | --- | --- | --- |
| 1 | P0 | Windows 完整卸载路径校验大小写绕过 | `src-tauri/src/removal.rs` | 已修复（补 Windows 大小写单测，待 Windows CI 验证） |
| 2 | P0 | 自更新未装配置时创建 `.mpvkit/owner.json` | `src-tauri/src/updates.rs`、`app_settings.rs` | 已修复（`lock_target` + 缺配置单测 Linux 通过） |
| 3 | P0 | 任务弹窗错误警告内“重试”导致空白死弹窗 | `src/App.tsx` | 已修复（`check.mjs` 的 Edge 无头复验通过） |
| 4 | P0 | `savedDraft` 初始空串致启动失败时 `dirty` 恒为真 | `src/App.tsx` | 已修复（默认序列化为初值） |
| 5 | P0 | `--save-playback` 早退截断异步 `startup` 日志线程 | `src-tauri/src/main.rs` | 已修复（日志初始化移至 helper 分派后） |
| 6 | P0 | Linux `open_directory` 复用 `mpv::capture` 超时误报 | `src-tauri/src/platform/linux_desktop.rs` | 已修复（`Stdio::null()` 直接 `spawn`） |
| 7 | P0 | `updates::fetch` 缺连接超时与重定向域名白名单 | `src-tauri/src/updates.rs` | 已修复（10s 超时 + 白名单 + 单测 Linux 通过） |
| 8 | P1 | 重复 `--list-options`、字体 9 次哈希（~235 MB）与反复解析 JSON | `mpv.rs`、`portable.rs`、`deploy.rs`、`tasks.rs`、`config.rs` | 已修复（共享缓存/去重/`OnceLock`，68 Rust 单测通过） |
| 9 | P1 | 外观 15s 轮询 + 事件回环致 Linux 主线程派生子进程 | `src/App.tsx`、`linux_appearance.rs`、`appearance.rs` | 已修复（仅状态变更发事件，轮询仅调 `apply_appearance`） |
| 10 | P1 | 下载进度未节流、`createTheme` 重建与全量 Mantine CSS | `components.rs`、`updates.rs`、`src/App.tsx` | 已部分修复（80ms/百分比节流 + `useMemo`；故意保留全量 CSS 防无视觉 E2E 回归） |
| 11 | P1 | 窗口每次获焦无节流全量重算 `setup_status` | `src/App.tsx`、`setup.rs` | 已修复（`mpv` 探测进程缓存 + 前端 2s 节流） |
| 12 | P1 | 设置页“应用更新”行字号/字重与规范不一致 | `src/app-updates.tsx` | 已修复（统一 `size="sm"` / `size="xs"`） |
| 13 | P1 | 英文“节能”名称冲突（`Efficient` vs `Power saving`） | `src/i18n.ts` | 已修复（统一 `Power saving`，`frontend.test.mjs` 通过） |
| 14 | P1 | 更新日期格式化读取滞后的 `documentElement.lang` | `src/app-updates.tsx` | 已修复（显式传 `locale`） |
| 15 | P1 | 后端过时/硬编码中文报错、UTF-8 尾部截断与恢复后未刷新草稿 | `windows.rs`、`portable.rs`、`native_core.rs`、`deploy.rs`、`App.tsx` | 已修复（拆分错误码/UTF-8 边界截断/`package_interrupted`/刷新草稿） |
| 16 | P2 | 弹窗错误缺 `role="alert"`、核对 `Menu` 回焦与 `logsAvailable` | `src/App.tsx` | 已修复（已加 `role="alert"`、核对 `core-menu.md`、同步 `logsAvailable`） |
| 17 | P1 | 许可说明过时（`input.conf menus`）及 `releaseReady=false` 裁定 | `components.rs`、`resources/catalog*.json`、`source-materials*.json`、`collect-app-notices.mjs` | 过时文案已同步，归属清单 `--check` 通过。维护者准许按固定上游直取范围发布，完整来源审阅仍记为未完成 |
| 18 | P2 | 前端 `notice`/`readOnly` 死代码、5 个废 i18n 键；`mpv.svg` 删除 | `src/App.tsx`、`src/i18n.ts`、`src/assets/mpv.svg` | 已清理（`mpv.svg` 及死状态/废键均已删除） |
| 19 | P2 | Rust 死命令/死字段/历史宏/`windows-sys` 未使用 feature | `commands.rs`、`error.rs`、`config.rs`、`portable.rs`、`Cargo.toml` 等 | 两个组件辅助函数已限定在 Linux 测试中，待 Windows CI 复验 |
| 20 | P2 | 4 个旧核心许可文件清理；Lua 魔法索引与过期文本同步 | `resources/licenses/*`、`mpvkit.lua`、`PKGBUILD`、`preview.jsx`、`ui-guidelines.md` | 已清理（4 旧许可已删；Lua/`PKGBUILD`/`preview.jsx` 已同步；`mpvkit.lua` 真机策略测试通过） |
| 21 | 测试 | 补齐 #1/#2/#7/#15 及前端弹窗/初始 `dirty` 自动化回归 | Rust 单测、`scripts/frontend.test.mjs`、`docs/preview/check.mjs` | 已补充（Linux Rust 68 项、前端 2 项及 Edge 离线预览通过；Windows Rust 单测因 Clippy 失败未执行） |

### 2026-12-09 补充审计

| 级别 | 发现 | 修复与复验 |
| --- | --- | --- |
| 发布阻塞 | Windows 测试目标编译 `components::prepare_install` / `prepare_selected`，但只在 Linux 原生测试中调用。Clippy 将 `dead_code` 视为错误，Windows 单测未执行。[组件函数](../../src-tauri/src/components.rs) · [Windows CI 日志](https://github.com/Leovikii/mpvkit/actions/runs/48253970628/job/148131289510) | 将两个函数限定在 Linux 测试目标。复跑双端 PR CI。 |
| P1 | 播放器菜单保存读取 `mpv.conf` 生成新内容后，`prepare_update` 才为该文件读取变更前摘要。如果编辑器在两次读取之间完成保存，执行会接受后一次摘要并写入根据旧内容生成的配置，覆盖刚保存的手工改动。[生成与准备](../../src-tauri/src/config/portable.rs) · [摘要与提交](../../src-tauri/src/deploy.rs) | 对生成载荷使用的原始内容同步取摘要，并保留到持锁复核。增加一项在生成与准备之间改写配置的回归。 |
| P1 | 应用持续聚焦时，系统深浅色改变但材质状态保持相同（例如无模糊的 Wayland 会话），后端会调整原生背景，前端轮询只更新材质布尔值，Mantine 仍使用旧主题，直至焦点刷新。[前端轮询](../../src/App.tsx) · [Linux 外观](../../src-tauri/src/platform/linux_appearance.rs) · [Windows 外观](../../src-tauri/src/platform/appearance.rs) | 在外观通知中包含变化的主题/高对比状态。验收持续聚焦、材质不变时的系统主题切换。 |

本轮实际复验 `c6a6341`：Windows 前端构建、Edge 离线预览（双语、窄窗、200% 字号、动效、弹窗重试）、20 项 Node 测试及 `verify-release.mjs gate` 通过。逐字节核对 WSL Arch 源码与构建配置后一并通过前端构建、双端应用依赖许可清单（331/587、410/717）、Rust fmt/Clippy、68 项 Rust 测试（5 项默认忽略）、两项 MPV Lua 策略、桌面入口、Wayland 单实例与现存本版包的元数据、隔离安装/重装/卸载。该包仍为 `0.2.0rc1-1`，`namcap` 仅报告已知警告。本机 Node 版本与项目固定版本存在差异。PR CI 的固定版本前端与 Arch 检查通过，Windows Clippy 失败，汇总 CI 失败。[本轮 CI](https://github.com/Leovikii/mpvkit/actions/runs/48253970628)

补充审计的三项代码问题已修复。部署事务保留生成前的配置摘要，与较新摘要冲突时拒绝写入。外观通知和轮询返回深浅色、高对比和材质状态。WSL Arch fmt、Clippy 和 69 项 Rust 测试通过（5 项默认忽略），Edge 离线预览复验同材质下原生通知与轮询的主题切换。Windows Clippy/Rust 已在 `fc2366d` 通过，首轮 NSIS 探针因 runner 默认语言假设失败，已明确以简体中文和英文参数复验。[CI](https://github.com/Leovikii/mpvkit/actions/runs/48256860157)

正式版 `0.2.0` 在 WSL Arch 通过 21 项 Node 测试、69 项 Rust 测试、两项 Lua 策略、Wayland 单实例、包元数据及 `namcap`。补测发现 MPV 原生 `pseudo-gui` 默认 `idle=yes` 阻止队列结束时退出，已改用 `idle=once` 并将预设升为修订 5。修订 5 的 WSL fmt、Clippy 和 69 项 Rust 单测通过。使用 Arch 软件 Vulkan 驱动的 Wayland 原生回归通过，覆盖实际播放、队列结束、字幕、uosc、thumbfast、续播和卸载。重新构建修订 5 的 Arch 包并复跑真实 `pacman -U` 首装、归属核对（23 个文件齐全）、重装及卸载，全部通过。[修订 5 PR CI](https://github.com/Leovikii/mpvkit/actions/runs/48259668596)

WSLg 软件 Vulkan 扩展矩阵通过。横向和纵向各用一份 MPV 原生参考测量窗口边界，覆盖横屏、竖屏、超宽、4K、早期改尺寸与切集，以及 3 种画质 × 3 种 HDR 选项的软件渲染路径。显式 HTTPS 验收通过，程序下载并验证 uosc、thumbfast 与文楷字体固定字节。

内嵌前端的 debug 构建在 WSLg 通过 GTK/WebKit 原生界面测试，普通模式和 `GTK_THEME=HighContrast` 各一次。验证了 560×760、系统语言、主题实色、统一预览与安装、保存不重装增强组件、核心移除失败仍清除配置。KWin 最小尺寸、服务端装饰与 KWin 截图待对应环境验证。

Windows CI 的 Clippy、Rust 单测与七场景 NSIS 页面探针通过。一次性密钥包完成普通首装、完成页启动和同版静默重装。测试卸载后立即安装 rc.1 时，旧安装器退出码为 2。已修正测试，在重装前同时等待主程序、卸载器和卸载注册项全部清除，升级与重启仍待 CI 复验。[Windows 作业日志](https://github.com/Leovikii/mpvkit/actions/runs/48259668596/job/148150539690)

`9c75999` 在 Windows 2022 一次性 runner 通过 Clippy、62 项 Rust 测试（5 项默认忽略）、七场景页面探针、一次性密钥安装包首装、完成页启动、同版静默重装、拆除旧登记、从 rc.1 跨版本安装、单次重启与最终卸载。升级使用实际 NSIS updater 参数。安装包的生产密钥和真实公开更新链路由发布工作流与匿名验收复核。[双端 CI](https://github.com/Leovikii/mpvkit/actions/runs/48262348739)

---

## 三、未关闭设备与隔离系统验收矩阵

当前无 Linux 物理机环境，**Linux 平台在 WSL Arch 完成本版全量构建、测试与真实 `pacman -U` 包验收后即满足正式发布门槛**；下表保留无物理机或待隔离 Windows 系统的已知边界（不阻断 Linux 门槛）：

| 类别 | 遗留项与验证边界 | 状态 |
| --- | --- | --- |
| WSL Arch Linux 验收 | `/tmp/mpvkit-wsl` 下已完成 `pnpm build`（`tsc`+`vite`）、`pnpm test:frontend`（2 passed）、`release.test.mjs`（17 passed）、`ci-changes.test.mjs`（1 passed）、`verify-release.mjs gate`、`collect-app-notices.mjs --check`（双端 331/587、410/717）、`cargo fmt --check`、`cargo clippy --locked --all-targets -- -D warnings`、`cargo test --locked`（68 passed, 0 failed, 5 ignored）、`playback-policy.lua` / `window-policy.lua`（真实 `mpv v0.42.0`）、`desktop-file-validate`、`node docs/preview/build.mjs`、`python3 scripts/test-single-instance.py`（WSLg Wayland 全通过）、`makepkg`、`namcap`（0 Error 且无 world-writable 警告）、`packaged_metadata_matches_pacman`（1 passed）、`test-arch-package.sh` 与真实 `pacman -U` 安装/归属/重装/卸载 | 已通过（满足 Linux 发布门槛） |
| Linux 物理机 KDE Wayland | 真实 KDE KWin SSD、`ext_background_effect_v1` 模糊、`mpvkit-window.lua` 物理拖动/多屏 DPI、真实 Polkit 图形授权弹窗与硬件 Vulkan/HDR | 已知边界（无物理机，不阻断发布） |
| Windows 真实安装与更新 | 一次性 Windows runner 的真实 NSIS 首装、重装、跨版本升级、完成页启动、运行中更新重启与卸载 | 候选包和生产签名包均通过 |
| 硬件 HDR 与无障碍 | 真实 HDR 显示器/系统 HDR 输出矩阵、双端屏幕阅读器与键盘辅助技术完整走查 | 待设备验收 |

---

## 四、来源政策与合规门槛台账

1. **项目许可**：`GPL-3.0-or-later`（见 [COPYING.md](../../COPYING.md)、[LICENSE](../../LICENSE)）。
2. **来源与质量硬规则**：只从固定来源按精确版本号/提交/SHA-256 拉取；不直接执行远程安装脚本；不凭 GPU 型号、静态截图或占用率宣称画质/能效更好；系统 MPV 由 WinGet `shinchiro.mpv` / Arch `mpv` 管理，不随 MpvKit 分发。
3. **当前固定增强组件**（`resources/catalog*.json`）：
   - `uosc` `5.13.0`（commit `d124c2c930d69446448022851373e00ae592390d`，上游字节未修改；图标字体 `uosc_icons.otf` 已精确匹配 Google Material Icons Round Apache-2.0）
   - `thumbfast` commit `3b02f84d6f1fd2fd94110357e06b989883420a8c`（MPL-2.0，未修改）
   - `subtitle-font`（LXGW WenKai Screen `1.530`，OFL-1.1，未修改）
   - 2026-12-09 核对官方最新版。uosc 与字幕字体的稳定发行和资产摘要均与现有固定值一致。thumbfast 无正式 Release，固定至默认分支最新提交。已比对下载内容的 Git blob、大小和 SHA-256，随附 MPL 原文逐字节一致。[uosc](https://github.com/tomasklaen/uosc/releases/tag/5.13.0) · [thumbfast 提交](https://github.com/po5/thumbfast/commit/3b02f84d6f1fd2fd94110357e06b989883420a8c) · [字幕字体](https://github.com/lxgw/LxgwWenKai-Screen/releases/tag/v1.530)
   - thumbfast 更新后，WSL Arch fmt、Clippy、69 项 Rust 单测、三组件真实 HTTPS 下载和软件 Vulkan Wayland 播放通过。实际播放验证了缩略图生成与卸载。Wayland 首轮在控制台关闭后的空格用例超时，用新隔离根复跑通过。Windows 前端构建、21 项 Node 测试及 Edge 离线预览通过，Windows 原生安装与播放未为此次组件更新复跑。
4. **发布范围与来源审阅**：维护者明确要求本版固定截至 2026-12-09 的上游最新版并发布。MpvKit 安装包不分发组件本体，运行时从固定上游下载并核对 SHA-256。以下为仍未验证的范围，组件清单保留 `releaseReady=false`。
   - `uosc_textures.ttf` 来源历史已核对，但完整逐字形许可映射尚未完成。
   - `uosc` Go 辅助程序（`ziggy`）已保留 Go 1.23.1 LICENSE/PATENTS、三模块许可与源码选段，但完整链接适用与可重建性审阅尚未完成。
   - 本轮实际验证五份固定上游源归档、Go 模块 h1、随仓许可原文和发布 ZIP 中 Windows helper 的构建信息。发布 TTF 与固定源码 blob 逐字节一致。19 个 SVG 由维护者与对齐修复贡献者提交，字体和生成工程没有单列字形许可字段，工程未含最终对齐改动。历史 Windows helper 离线重建的内嵌构建信息匹配，产物大小和摘要不同。发布脚本的 `gate` 检查应用依赖清单的 `missingMaterials`。[固定上游源码树](https://github.com/tomasklaen/uosc/tree/d124c2c930d69446448022851373e00ae592390d/src/textures) · [历史 helper 重建](https://github.com/Leovikii/mpvkit/blob/5c03d9e928a8a592621d43043d2ebc11091004c8/docs/v0.1.0/evidence/2026-10-20-uosc-rebuild.md)
   - 使用经官方 SHA-256 核对的 Go 1.23.1 Linux SDK，关闭 Go 在线拉取后离线重建 Windows 和 Linux helper。实际选中源码分别有 951 和 995 份与固定归档一致，两个目标各有一份 SDK 自带的生成文件。构建信息、函数名与偏移/大小、标准化源码路径对应一致。Windows 核对 5902 个函数和 583 条路径，Linux 核对 5971 个函数和 620 条路径。两端重建完整摘要仍不同，Linux 代码段也存在字节差异。已从 Linux 材料清单移除未出现在其构建信息中的 `golang.org/x/sys`，现有随附版权原文保留。已核对程序从固定上游直取 uosc ZIP，MpvKit 安装包不携带或镜像字体与 helper。[Go 官方 SDK](https://go.dev/dl/?mode=json&include=all) · [Linux 构建信息](../../resources/source-materials-linux.json)
5. **随仓保留的机器核验依据（脚本硬编码引用，不得删除）**：
   - [go-notice-excerpts.json](../v0.1.0/evidence/2026-10-20-go-notice-excerpts.json)、[scroll-bar-license.json](../v0.1.0/evidence/2026-10-20-scroll-bar-license.json)、[uosc-go-toolchain.json](../v0.1.0/evidence/2026-10-20-uosc-go-toolchain.json)、[uosc-source-archives.json](../v0.1.0/evidence/2026-10-20-uosc-source-archives.json)。

---

## 五、当前未检查范围

- Windows 完整播放器 E2E 套件（`native-v016.test.mjs`）本轮未复跑。公开更新清单和包签名已验，Windows 跨版本验收直接调用了签名安装器的 updater 参数。
- 本轮通过 uosc 来源校验、helper 重建脚本和 Go 声明的 11 项单测，并用固定 Go 源码复核随仓声明 47 项。npm 当前返回的 `2.3.8.json` 为 2908 字节，已核对包名、版本与 tarball 的 SHA-512 完整性后录入新元数据摘要。包 tarball、两份源归档和许可原文摘要保持一致，滚动条许可 5 项测试通过。[滚动条许可固定证据](../v0.1.0/evidence/2026-10-20-scroll-bar-license.json)
- 仍未逐行审阅 Rust 各子测试模块与 Windows 原生测试脚本全部源码实现；`#10` 按需 CSS 拆分因无视觉 E2E 回归环境暂未启用。
