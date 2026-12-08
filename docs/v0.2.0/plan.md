# v0.2.0 正式版开发方案

更新：2026-12-08。当前已进入 **v0.2.0 正式版**开发阶段；代码与公开预发布基线版本仍保持 `v0.2.0-rc.1`（标签 `c0a43f1` / `dev` `5c03d9e`，预设修订 4）。批次 1–3、`#17` 过时文案同步与 `#21` 回归测试已在工作树落实，WSL Arch Linux 验收已通过；批次 4 的 `releaseReady` 裁定、Windows CI/隔离系统验收与升版发布待后续授权执行，不移动既有标签。进度、审计缺陷状态与实测边界统一记入[台账](ledger.md)。

## 阶段目标与假设

- **假设负载**：单机单桌面会话、单 MpvKit GUI 实例 + 1 到多个 MPV 进程并发调用 `--save-playback`，偶发触发系统包管理器与自更新。
- **架构原则**：维持现有单 Rust crate + Tauri 2 + React/Mantine 边界，不新增偏好数据库、插件系统或外部桥接 Lua；如批次 1–3 不改变生成的配置文件语义，预设修订保持 `4`。

## 分批改造计划（#1–#21）

### 批次 1：P0 安全与高危 Bug 收敛

| # | 位置 | 问题根因 | 最小修复与验证 |
| --- | --- | --- | --- |
| 1 | `src-tauri/src/removal.rs:L56-118` | `validate_root` 在 Windows 上直接用区分大小写的 `Path::starts_with`/`eq` 比对系统与用户目录，遇小写或混合大小写 `MPV_HOME` 会绕过完整卸载保护 | 增 `path_eq`/`path_starts_with`（Windows 按路径组件 `to_ascii_lowercase()` 比较，Linux 保持区分）+ 大小写混合单测 |
| 2 | `src-tauri/src/updates.rs:L550-561`、`app_settings.rs:L99` | `install_app_update` 调用 `deploy::acquire` 持锁，会在未安装配置前建出 MPV 目录与 `.mpvkit/owner.json`，或被未归属目录阻断自更新 | `updates.rs` 改用 `deploy::lock_target` 后再 `status()`；评估 `app_settings::save` 同步改 `lock_target` + 集成单测 |
| 3 | `src/App.tsx:L345, L351` | 预览报错时，弹窗 `Alert` 内“重试”按钮仅清错误并调 `refresh()`，与底栏“重新准备”重复且点后留下空白死弹窗 | 删除弹窗 `Alert` 内 `retry` 按钮，仅留底栏“重新准备”“关闭”及 `winget_missing` 快捷入口 + 预览断言 |
| 4 | `src/App.tsx:L50, L69, L137` | `savedDraft` 初始为空串 `''`，启动读取失败或非桌面模式下 `dirty` 恒为 `true`，阻断关窗与软件更新 | `savedDraft` 初始值改为 `JSON.stringify(defaultSettings)` + 预览/前端断言 |
| 5 | `src-tauri/src/main.rs:L34-37` | `--save-playback` helper 在早退前调用 `logging::initialize()`，每次切设置派生异步写 `startup` 后直接 `exit()` 强杀线程 | 将 `logging::initialize()` 移至 `--save-playback` 分派之后，仅 GUI 会话记录 `startup` |
| 6 | `src-tauri/src/platform/linux_desktop.rs:L127-142` | `open_directory` 复用 5 秒超时的 `mpv::capture` 调 `xdg-open`，冷启动超 5 秒会被强杀并误报“MPV 查询超时” | 参照 `linux.rs:L222-228` 用 `Stdio::null()` 直接 `spawn()`，失败报 `open_failed` |
| 7 | `src-tauri/src/updates.rs:L228-237` | `fetch` 未设 `connect_timeout` 与重定向域名/协议白名单，且每次分页/拉取清单都重建 `Client` | 补 10s `connect_timeout` 与 HTTPS + GitHub 白名单 `redirect::Policy`，同次 `inspect()` 复用 `Client` + 单测 |

### 批次 2：P1 性能与核心交互体验

| # | 位置 | 问题根因 | 最小修复与验证 |
| --- | --- | --- | --- |
| 8 | `mpv.rs`、`config/portable.rs`、`preferences.rs`、`deploy.rs`、`tasks.rs`、`config.rs`、`config/menu.rs` | `inspect` 与 `ensure_managed_options` 重复跑 `--list-options`；`prepare_portable_mode` 经过 `require_components` / `watched` / `retain_files` / `prepare_install` / 双重 `validate_plan`，单次在 MPV 切设置把 26.1 MB 字体哈希 **9 次（~235 MB）**、`mpv.exe` 哈希 3 次；`reapply` 重复 `setup::status`；每次渲染/生成重解析内嵌 JSON | 合并 `--list-options`；`prepare_portable_mode` 改用 `deploy::prepare_update` 跳过 `retain_files` 读盘、`guards` 去重，`execute` 仅持锁后全量校验；`tasks::prepare_install` 复用 `report`；`profiles()` 与 `menu-text.json` 用 `OnceLock` 缓存 |
| 9 | `src/App.tsx:L81-120`、`linux_appearance.rs`、`linux_desktop.rs`、`appearance.rs` | 15s 轮询与 `"appearance-changed"` 事件触发前端二次调 `desktop_environment()`，在 Linux GTK 主线程每 15s 派生 6 次 `kreadconfig6` + 3 次同步 D-Bus | `linux_appearance::apply` 不再调 `system_languages()`；`apply_appearance` 仅在 `material` 变化时发事件；断开 15s 定时器中 Linux 主线程同步派生 |
| 10 | `components.rs`、`updates.rs`、`src/App.tsx:L11, L66` | 下载按缓冲即发 IPC；`createTheme` 每次渲染重建；全量引入 `@mantine/core/styles.css` 使单 chunk 超 500 kB | 下载进度按百分比变化或 ≥80ms 节流（首尾必发）；`theme` 用 `useMemo`；评估按需引入 Mantine `global.css` + 所用组件 CSS 并验证原生样式 |
| 11 | `src/App.tsx:L114`、`setup.rs` | 每次窗口获焦无节流全量哈希并起 MPV 进程 | 对 `mpv` 探测按 `(path, mtime, len)` 做进程内缓存，前端 `focus` 触发的 `refresh()` 加 2s 去重节流 |
| 12 | `src/app-updates.tsx:L76-86` | “应用更新”行主文案用 `fw={500}`（16px/500）、辅文用 `size="sm"`（14px），违背 `14px/400` + `12px/400` 规范 | 主文案改 `size="sm"`，辅文改 `size="xs" c="dimmed"` |
| 13 | `src/i18n.ts:L131` | 管理器英文“节能”为 `"Efficient"`，与菜单/文档 `"Power saving"` 不一致 | 统一为 `"Power saving"` |
| 14 | `src/app-updates.tsx:L92` | 发布日期读取渲染后才同步的 `document.documentElement.lang` | 将 `locale` 显式传入 `useAppUpdates` |
| 15 | `windows.rs`、`portable.rs`、`native_core.rs`、`deploy.rs`、`App.tsx:L207` | `windows.rs` 含“首个开发版本”且 `open_repository`/`open_app_installer` 误报默认应用错误；`portable.rs:L311` 提已删复选框；`native_core.rs` 提前关终端误报 `file_unavailable` 且 8192 字节尾部截断劈断 UTF-8；`deploy.rs` 冲突项硬编码中文；`recover` 后未 `loadDraft()` | 拆分错误码与过时提示、UTF-8 字符边界截断（补单测）、清除硬编码中文冲突文案、`recover` 成功后调 `loadDraft()` |
| 16 | `src/App.tsx:L240, L284-286, L345` | 弹窗错误 `Alert` 缺 `role="alert"`；`Menu` `returnFocus` 需核对 Mantine 9.7.3；`logsAvailable` 仅点击后更新 | 补 `role="alert"`，核对 `Menu` 焦点回位，进入设置页时同步 `logs_available` |

### 批次 3：P2 死代码清理与静态文本同步

- **已完成清理（本轮文档整理同步删除，全仓 0 引用）**：`src/assets/mpv.svg`（及空目录）、`resources/licenses/ffmpeg-GPL-3.txt`、`mpv-Copyright.txt`、`mpv-GPL-2.txt`、`mpv-LGPL-2.1.txt`。
- **待清理代码（#18–#20）**：
  - 前端：`App.tsx` 删除未赋值的 `notice` state、不可达 `prepareSettings(readOnly = true)` 与 `{kind: "configuration", readOnly}` 分支，`request` ref 改局部变量；`i18n.ts` 删除 5 个 0 调用键（`previewConfig`、`status`、`playback`、`maintenance`、`download`）。
  - Rust：删除 `commands::deployment_status`、`AppError.retryable`、`config::relative!` 宏与 `component_path`、`config/portable.rs:L296, L314-320` 重复读与死分支；将仅测试调用的 `components::prepare_install`/`prepare_selected` 与 `deploy::prepare_uninstall` 收口为 `#[cfg(test)]`，收敛 `main.rs` 多余 `pub mod`；清理 `Cargo.toml` 4 个未使用 `windows-sys` feature（`LibraryLoader`、`Security`、`Security_Authorization`、`Threading`）并显式声明 `Win32_UI_Controls`。
  - Lua 与模板：`resources/scripts/mpvkit.lua:L132-133` 将 `items[13]`/`items[19]` 脆弱索引改为项内直接声明 `separator = true`；同步 `packaging/arch/PKGBUILD` `pkgver` 与 `docs/preview/preview.jsx` 模拟版本。
- **保留脚本（不得误删）**：`docs/testing.md` 列出的全部来源核验与跨端原生测试脚本。

### 批次 4：正式版合规裁定、真机验收与发布（#17）

1. **合规与文本同步（#17）**：更新 `components.rs:L558`（`uosc-MpvKit-modifications.txt`）及 `resources/catalog*.json`、`resources/source-materials*.json` 中过时的 `"input.conf menus"` 描述为 `scripts/mpvkit.lua`；由维护者裁定 `uosc_textures.ttf` 许可映射、Go helper 材料及 `releaseReady`（未齐备前严禁静默改为 `true`）。
2. **真机/WSL Arch 验收**：当前无 Linux 物理机环境，Linux 平台以 WSL Arch 测试验收通过即满足正式发布门槛（KWin SSD、真实 Vulkan/HDR 与图形 Polkit 代理记为无物理机已知边界，不阻断发布）；Windows 隔离系统边界按[台账](ledger.md#三未关闭设备与隔离系统验收矩阵)继续追踪。
3. **发布收尾**：升版 `package.json`、`src-tauri/tauri.conf.json`、`src-tauri/Cargo.toml` 至 `0.2.0`，新建 `docs/v0.2.0/notes.md` 并清理 `docs/v0.2.0-rc.1/notes.md`，同步用户向 `README.md`，经 PR CI → `main` 自动发布与六项匿名核验完成发布。

## 不变红线与验证门禁

- 保留默认配置 + 设置两页窄窗、#A84BD6、Windows Mica / Linux KWin 系统装饰、固定上游 `uosc 5.13.0` 原文与公开接口、四项选中即保存及原生 WinGet/Pacman 交互。
- 代码改动需全量通过：`pnpm build`、`pnpm test:frontend`、`node --test scripts/release.test.mjs`、`node --test scripts/ci-changes.test.mjs`、`node scripts/collect-app-notices.mjs --check`（及 `--linux --check`）、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test --locked`、`node docs/preview/build.mjs`、`node docs/preview/check.mjs`，以及[测试入口](../testing.md)中的双端原生回归。

## 后续 agent 接手

1. 先读本方案、[台账](ledger.md)、[当前基线](../current.md)与[开发规范](../../AGENTS.md)，检查 `git status`。
2. 保持所有已发布标签（含 `c0a43f1`）不变，按批次 1 → 4 顺序执行，跨批次或涉及版本/合规/发布前确认授权。
3. 每批实施后直接在[台账](ledger.md)更新状态、验证命令与实测边界，不再新增零散文档。
