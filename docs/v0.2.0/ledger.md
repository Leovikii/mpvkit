# v0.2.0 台账（基线、缺陷、合规与验收）

更新：2026-12-08。本台账合并原 `rc.1` 发布证据、原 `v0.1.0` 验收/来源台账及本版审计追踪，是 v0.2.0 正式版唯一的进度与验收记录。当前工作树已落实批次 1–3 修复与清理并完成 WSL Arch Linux 验收；版本号仍保持 `0.2.0-rc.1`，`releaseReady` 仍为 `false`。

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
| 3 | P0 | 任务弹窗错误警告内“重试”导致空白死弹窗 | `src/App.tsx` | 已修复（已加 `check.mjs` 断言，待浏览器跑） |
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
| 17 | P1 | 许可说明过时（`input.conf menus`）及 `releaseReady=false` 裁定 | `components.rs`、`resources/catalog*.json`、`source-materials*.json`、`collect-app-notices.mjs` | 过时文案已同步（归属清单已重新生成并 `--check` 通过）；`releaseReady` 待正式版前裁定 |
| 18 | P2 | 前端 `notice`/`readOnly` 死代码、5 个废 i18n 键；`mpv.svg` 删除 | `src/App.tsx`、`src/i18n.ts`、`src/assets/mpv.svg` | 已清理（`mpv.svg` 及死状态/废键均已删除） |
| 19 | P2 | Rust 死命令/死字段/历史宏/`windows-sys` 未使用 feature | `commands.rs`、`error.rs`、`config.rs`、`portable.rs`、`Cargo.toml` 等 | 已清理（宏/死命令/`#[cfg(test)]` 收口、`windows-sys` feature 精简） |
| 20 | P2 | 4 个旧核心许可文件清理；Lua 魔法索引与过期文本同步 | `resources/licenses/*`、`mpvkit.lua`、`PKGBUILD`、`preview.jsx`、`ui-guidelines.md` | 已清理（4 旧许可已删；Lua/`PKGBUILD`/`preview.jsx` 已同步；`mpvkit.lua` 真机策略测试通过） |
| 21 | 测试 | 补齐 #1/#2/#7/#15 及前端弹窗/初始 `dirty` 自动化回归 | Rust 单测、`scripts/frontend.test.mjs`、`docs/preview/check.mjs` | 已补充（Linux Rust 68 项与前端 2 项通过；Windows 单测及 `check.mjs` 待对应环境执行） |

---

## 三、未关闭设备与隔离系统验收矩阵

当前无 Linux 物理机环境，**Linux 平台在 WSL Arch 完成本版全量构建、测试与真实 `pacman -U` 包验收后即满足正式发布门槛**；下表保留无物理机或待隔离 Windows 系统的已知边界（不阻断 Linux 门槛）：

| 类别 | 遗留项与验证边界 | 状态 |
| --- | --- | --- |
| WSL Arch Linux 验收 | `/tmp/mpvkit-wsl` 下已完成 `pnpm build`（`tsc`+`vite`）、`pnpm test:frontend`（2 passed）、`release.test.mjs`（17 passed）、`ci-changes.test.mjs`（1 passed）、`verify-release.mjs gate`、`collect-app-notices.mjs --check`（双端 331/587、410/717）、`cargo fmt --check`、`cargo clippy --locked --all-targets -- -D warnings`、`cargo test --locked`（68 passed, 0 failed, 5 ignored）、`playback-policy.lua` / `window-policy.lua`（真实 `mpv v0.42.0`）、`desktop-file-validate`、`node docs/preview/build.mjs`、`python3 scripts/test-single-instance.py`（WSLg Wayland 全通过）、`makepkg`、`namcap`（0 Error 且无 world-writable 警告）、`packaged_metadata_matches_pacman`（1 passed）、`test-arch-package.sh` 与真实 `pacman -U` 安装/归属/重装/卸载 | 已通过（满足 Linux 发布门槛） |
| Linux 物理机 KDE Wayland | 真实 KDE KWin SSD、`ext_background_effect_v1` 模糊、`mpvkit-window.lua` 物理拖动/多屏 DPI、真实 Polkit 图形授权弹窗与硬件 Vulkan/HDR | 已知边界（无物理机，不阻断发布） |
| Windows 真实安装与更新 | 隔离用户/VM 下正式签名 NSIS 首装、同版重装、跨版本升级、卸载、安装完成页“启动 MpvKit”、运行中程序处理与 `updater` 单次自动重启 | 待隔离系统验收 |
| 硬件 HDR 与无障碍 | 真实 HDR 显示器/系统 HDR 输出矩阵、双端屏幕阅读器与键盘辅助技术完整走查 | 待设备验收 |

---

## 四、来源政策与合规门槛台账

1. **项目许可**：`GPL-3.0-or-later`（见 [COPYING.md](../../COPYING.md)、[LICENSE](../../LICENSE)）。
2. **来源与质量硬规则**：只从固定来源按精确版本号/提交/SHA-256 拉取；不直接执行远程安装脚本；不凭 GPU 型号、静态截图或占用率宣称画质/能效更好；系统 MPV 由 WinGet `shinchiro.mpv` / Arch `mpv` 管理，不随 MpvKit 分发。
3. **当前固定增强组件**（`resources/catalog*.json`）：
   - `uosc` `5.13.0`（commit `d124c2c930d69446448022851373e00ae592390d`，上游字节未修改；图标字体 `uosc_icons.otf` 已精确匹配 Google Material Icons Round Apache-2.0）
   - `thumbfast` commit `0f711de3138c9bd6718209d819ac54022c23ded2`（MPL-2.0，未修改）
   - `subtitle-font`（LXGW WenKai Screen `1.530`，OFL-1.1，未修改）
4. **`releaseReady=false` 未关闭合规缺口**：
   - `uosc_textures.ttf` 来源历史已核对，但完整逐字形许可映射尚未完成。
   - `uosc` Go 辅助程序（`ziggy`）已保留 Go 1.23.1 LICENSE/PATENTS、三模块许可与源码选段，但完整链接适用与可重建性审阅尚未完成。
5. **随仓保留的机器核验依据（脚本硬编码引用，不得删除）**：
   - [go-notice-excerpts.json](../v0.1.0/evidence/2026-10-20-go-notice-excerpts.json)、[scroll-bar-license.json](../v0.1.0/evidence/2026-10-20-scroll-bar-license.json)、[uosc-go-toolchain.json](../v0.1.0/evidence/2026-10-20-uosc-go-toolchain.json)、[uosc-source-archives.json](../v0.1.0/evidence/2026-10-20-uosc-source-archives.json)。

---

## 五、当前未检查范围

- Windows 侧 Rust 编译、Clippy 与 `#[cfg(target_os = "windows")]` 单元测试（含 `#1` 大小写路径与 `#15` 提示文案拆分等）：本机无 Windows MSVC/Rust 工具链，待 PR CI `windows-2022` 或本机安装后验证。
- Windows 原生 E2E 套件（`native-v016.test.mjs`、`test-windows-installer.mjs`）及隔离系统下签名 NSIS 安装/升级/自更新验收。
- `node docs/preview/check.mjs` Playwright 无头浏览器断言（本机无 Windows `node_modules` 且 WSL 无浏览器，已验证 `preview.html` 构建成功，待浏览器环境执行）。
- `scripts/verify-scroll-bar-license.test.py` 依赖未入库的 `.local/source-research/scroll-bar-mapping/2.3.7.tgz`，未在无本地研究包环境下运行。
- 仍未逐行审阅 Rust 各子测试模块与 Windows 原生测试脚本全部源码实现；`#10` 按需 CSS 拆分因无视觉 E2E 回归环境暂未启用。
