# MpvKit：全局开发规范与工程手册

更新：2026-12-31。本文是 MpvKit 唯一的全局开发规范、架构基线、界面规范、测试与发布手册。

## 1. 当前状态与接手顺序

- **当前阶段**：已发布 [v0.2.2](https://github.com/Leovikii/mpvkit/releases/tag/v0.2.2)（预设修订 `6`），见[开发方案](docs/v0.2.2/plan.md)与[验收台账](docs/v0.2.2/ledger.md)。
- **兼容基线**：从 **v0.2.0 正式版**（`fb7079f`，预设修订 `5`）起支持升级与配置迁移。更早的测试版（含 v0.2.0 的 Alpha、Beta 和 RC）不再维护专用兼容逻辑或升级回归。保留正式版升级、预设 5 → 6、未来修订防降级和写入安全检查。
- **接手顺序**：1) 读本文、[开发方案](docs/v0.2.2/plan.md)、[台账](docs/v0.2.2/ledger.md)与 [README.md](README.md)；2) 检查 `git status`，保留用户未提交改动；3) 实施各批次前先核对授权范围，不移动既有 tag，不把历史批次授权扩展到新版本。
- **固定工具链**：**Rust 1.101.0**（`rust-toolchain.toml`）、**Node 24.24.0**、**pnpm 11.29.1**、**Tauri CLI 2.13.1**、**Mantine 9.9.3**。

## 2. 产品范围、架构基线与红线

- **定位与栈**：名称 MpvKit，仓库 `mpvkit`；Tauri 2 + React + TypeScript + Mantine 9.9.3 + 单 Rust crate。同时维护 **Windows x64** 与 **Arch/CachyOS x86_64（KDE Wayland）**，不扩展 ARM、X11 或其他发行版。Linux 发布以 WSL Arch 通过第 4 节的项目验收为准。
- **项目职责**：MpvKit 管理 MPV 的安装与配置，负责预设生成、自有 Lua 和界面、组件部署、用户数据保护、系统集成及自身打包更新。播放、解码和渲染由 MPV 及其依赖实现，设备输出由系统、驱动与硬件决定。第三方组件按公开接口集成。
- **单实例与两页架构**：官方单实例插件唤回窗口；`--core-command` 与 `--save-playback` 在初始化前独立分派。默认配置页 + 右上角带标准齿轮图标的轻量“设置”按钮（设置页左上角返回箭头，无侧栏），安装前允许编辑且草稿跨页保留（关窗提示放弃）。配置页首屏仅留画质；“播放增强”直接展示 `uosc`、`thumbfast`、字幕字体的用途、已装版本与状态（无逐组件开关）；高级区保留配置目录打开、修改时间、重新应用配置与来源折叠。设置页含语言、明暗、MPV 并列操作按钮（未安装仅“安装”，已安装并列“更新 / 卸载”，不套下拉菜单）、应用更新（就绪 3 秒后检查一次，可选接收预览版）与底部对齐的日志/仓库按钮。
- **安装、保存与卸载**：预览只读本地文件与内置组件摘要，不触发下载；涉及配置写入/覆盖/删除的操作统一预览、一次确认后执行（保存配置预览弹窗首屏仅展示路径与变更摘要，完整配置文件内容默认折叠）。核心安装/更新由原生包管理器自身交互确认，直接拉起终端执行并展示进度与结果（不再套空壳前置确认），核心卸载保留一次确认。缺失核心先调原生包管理器并复核真实退出，失败/取消不继续；健康组件跳过，普通保存不重装组件。旧修订或已装配置缺修订号时显示“预设已更新”，设置文件缺必要播放字段按 `settings_invalid` 拒绝并保留原文件，点击后才确认差异并按当前页选择覆盖预设（保留未知内容与续播）。完整卸载经确认删除整个已展示配置根，默认不勾“同时卸载 MPV”，核心卸载失败不阻断配置清理；独立核心卸载保留配置。
- **核心与包管理**：Windows 固定 WinGet `shinchiro.mpv`（`winget` 源），Linux 固定 `/usr/bin/mpv` 与 `pacman`（`-S --needed -- mpv` / `-R -- mpv`，经 Konsole + `pkexec`）。原生终端交互并等待实际退出再复核，不代答、不后台更新、不自下载每日核心、不递归卸载依赖或刷新数据库；`--core-command` 仅返回退出码和最多 16 KiB 尾部输出。WinGet 无更新须同时复核 MPV 存在。
- **默认播放器**：配置页底栏仅放操作控件，左侧在 MPV 安装后按 MP4、MKV、WebM、AVI、MOV、MPEG 的实际关联显示未设、部分、全部或检测失败，获焦刷新。不常驻显示保存结果。Windows 只查有效关联并打开系统设置，支持时直达 MPV 专页。KDE 预览当前默认值、一次确认、执行前复核文件摘要与默认值，再经 `xdg-mime` 变更并逐项复核，保留系统设置入口，不改音频或图片。
- **播放默认与 uosc**：默认均衡、HDR Auto、音量 ±10、位置续播、LXGW WenKai Screen、`autofit=75%x75%`、`auto-window-resize=no`、`idle=once`、`keep-open=no`、`autocreate-playlist=filter` + `directory-mode=ignore`（同目录自然排序）、`sub-auto=fuzzy` 并追加 `sub/subs/subtitle/subtitles`（Linux 补常见大小写）、`alang/slang` 默认汉语→日语→英语→西班牙语（可手改保留）；不保留截图功能，不做硬件/分辨率检测或语种排序 GUI。右键与“更多”共用 Lua 菜单树，画质/HDR/自动连播/播完后选中即应用并经 FIFO 队列调 `--save-playback`（共用 `preferences::Update` 事务）保存，管理器保存/修复/重新应用保留菜单三项并仅同步当前画质。`uosc 5.13.0` 保持上游原文字节，仅用公开 `uosc.conf` 与公开菜单接口，无外观 bridge；自有 Lua 为 `mpvkit.lua` 与仅 Linux 部署的 `mpvkit-window.lua`（首帧落屏稳态 0.5s 后仅重设一次 `autofit`，用户介入则取消）。
- **结构与事务安全**：无第二个真实需求不引入插件系统、DI、DSL、数据库或常驻服务；优先复用标准库与现有依赖，新依赖须说明用途并提交锁文件。`commands.rs` 保持薄层，平台差异集中 `platform/`，公共配置不写死 D3D11/字体/路径分隔符。不拼接 shell 命令，传参执行外部程序，后台辅助不弹黑框。写入/覆盖/清理须基于明确归属，变更前预览、执行前复核指纹/摘要与过期守卫；使用按配置根绝对路径摘要建于同级目录的稳定文件锁与当前事务 `staging/` / `recovery/`，不建历史备份库。日志位于应用数据根 `logs/`，仅记白名单脱敏字段与错误码（单条 8 KiB / 单文件 1 MiB / 总上限 4 MiB / 7 天轮转），不记媒体路径、密码或终端全文，失败不阻断业务。
- **预设修订号**：仅使用一个整套 `PRESET_REVISION`；首次完整安装/重新应用成功才写入 `.mpvkit/install.json`，普通保存不抬升，未记录时不自动重写。遇到更高修订，提示更新应用并阻止配置保存、修复、重新应用和播放菜单写回，保留恢复和经确认的完整卸载。安装/完整重新应用按当前语言生成单语言菜单文本，切语言不自动重写。
- **来源与诚实声明**：固定组件与构建信息须标明真实来源/许可，仅从固定上游按版本/提交/SHA-256 直取；不凭 GPU 型号或静态截图宣称画质/能效更好；无实际依据时用已知限制替代空泛 `TODO`。

### 原生目录与启动边界

| 数据 | Windows | Linux |
| --- | --- | --- |
| 系统核心 | WinGet 登记及已知 Program Files 位置 | `/usr/bin/mpv` |
| 应用偏好 | `%LOCALAPPDATA%/io.github.mpvkit/mpvkit.json` | `$XDG_DATA_HOME/io.github.mpvkit/mpvkit.json`（回退 `~/.local/share`） |
| MPV 配置根 | `MPV_HOME` → 相邻 `portable_config` → `%APPDATA%/mpv` | `MPV_HOME` → `XDG_CONFIG_HOME/mpv` 或 `~/.config/mpv`（回退 `~/.mpv`） |
| 播放期 helper | `scripts/mpvkit.lua` 内嵌管理器绝对路径 | 同左（系统包固定 `/usr/bin/mpvkit`） |

- 仅探测已知本地位置；相对路径、符号链接、Windows 重解析点、多处核心或多目录歧义均阻断，不自定义路径或自动合并/迁移。`.mpvkit/` 存 `owner.json`、`install.json`、`settings.json`、`pending.json` 及事务目录。
- Debug 仅在显式 `MPVKIT_TEST_MODE=1` + 合法绝对 `MPVKIT_TEST_ROOT` 下启用隔离覆写。

### 源码导航

| 模块 | 首要文件 |
| --- | --- |
| 前端 UI / 更新 / 文案 | `src/App.tsx`、`src/app-updates.tsx`、`src/i18n.ts`、`src/types.ts`、`src/brand.ts`、`docs/preview/` |
| 命令与操作编排 | `src-tauri/src/commands.rs`、`tasks.rs`、`setup.rs`、`removal.rs` |
| 配置与播放偏好 | `src-tauri/src/config.rs`、`config/portable.rs`、`config/menu.rs`、`preferences.rs`、`resources/` |
| 组件下载与安全事务 | `src-tauri/src/components.rs`、`deploy.rs` |
| 平台路径、核心与外观 | `src-tauri/src/platform/`（`windows*.rs`、`linux*.rs`、`appearance.rs`、`blur.rs`、`desktop.rs`） |
| 更新、日志与探测 | `src-tauri/src/updates.rs`、`logging.rs`、`native_core.rs`、`mpv.rs` |

## 3. 界面与前端规范（WinUI 3 / Mantine 9.9.3）

- **查阅前置规则（强约束）**：**设计及修改前端前，必须先调取 `https://mantine.dev/llms.txt` 查阅组件用法，按索引按需调用目标文档以节省 token**（仓库内不再保存完整 Mantine 文档快照），并结合项目锁定的 Mantine 9.9.3 类型声明核对 props 与 Styles API。
- **技术边界**：采用 WinUI 3 / Fluent 原则与 Mantine 9.9.3（不引入第二套控件封装或表单引擎，不用 PostCSS preset，不依赖内部私有类名或运行时 CDN）；根节点仅一个 `MantineProvider`（`createTheme` 统一主题、`respectReducedMotion: true`），先导 `@mantine/core/styles.css` 再导 `src/style.css`；`vite.config.ts` 仅忽略 `"use client"` 告警；React 仅维护状态与受控 IPC。
- **视觉基线**：窗口默认 `560×760`、最小 `480×600`、内容最大宽 `720px`；留白遵循 `4/8/12/16/24/32`（水平内边距 `24px`，宽 `<=520px` 时 `16px`），每页仅一个 `h1`，底部操作区固定不遮末行。Windows 字体优先 `"Segoe UI Variable", "Segoe UI", "Microsoft YaHei UI", sans-serif`，Linux 用系统 CJK Sans；页标题 `28/600`、组标题 `14/600`（下距 8、组间 24）、行主文 `14/400`、辅文 `12/400`。卡片/输入/按钮/`Badge` 圆角 `4px`（`Badge` 默认 `radius="sm"`、`fw={500}`）、弹窗 `8px`；设置行最小高 `64px`、内边距 `16px`（左说明、右控件）；强调色采用 **Catppuccin Mocha Mauve 紫色系**（保留 `autoContrast: true`，暗色主操作实心按钮使用 `#CBA6F7` 底和 `#1E1E2E` 文字，悬停底色 `#DABEFA`，暗色品牌、灰色及橙红绿黄语义色的 `light` 变体 覆写为柔和半透明表面以替代 Mantine 9 默认黑底白字；浅色主强调同族 Latte Mauve `#8839EF`，不可自定义），状态须带文本，高对比回退系统色；Windows 保留 DWM Mica，Linux 保留 KWin 系统标题栏装饰与 Wayland 模糊/实色兜底（不建 GTK HeaderBar）。
- **文案与信息呈现（强约束）**：文案必须简洁直白，不得滥用说明性注释文本；**严禁使用中点连字符（`·`）拼接多项元信息**（如版本、状态、来源、时间等），优先通过清晰的标题层级、Mantine `Badge`、图标与 `Group` 间距结构化呈现。
- **控件、弹窗、动效与无障碍**：输入关联可见 `label` 或 `aria-labelledby`；`Button` 显式 `type` 与真实 `disabled`；`Accordion` 保持 heading 层级且 `Control` 内不嵌按钮；页面与弹窗用 `ScrollArea` / `ScrollArea.Autosize`（8px 轨道、`type="auto"`，避免双滚动条）。确认/下载/校验/安装/结果留在同一 `Modal`（宽 560，复杂明细至 720），不叠第二层确认；已知总量用 `Progress` + 百分比，未知阶段用 `Loader` + 一行状态；普通结果 `role="status"` + `aria-live="polite"`，真实错误用 `Alert`（`role="alert"`）；危险操作默认聚焦取消/关闭；禁用触发按钮前存 `previewOrigin` 并在关闭时回焦。动效仅保留切页 `Transition`（`fade-up` 200ms `ease-out`）、`Accordion`（180ms）、`Modal`（160/120ms）、`Tooltip`（120/90ms），尊重 `prefers-reduced-motion` 且不延迟业务切换。修改 UI/文案时同步更新 `docs/preview/` 并跑通离线检查。

## 4. 开发测试与验收入口

常规测试始终在全新临时隔离根运行，不得改动开发者真实配置、注册表或默认播放器。

### 测试职责与选取原则

每项测试都应能指出它能发现的 MpvKit 缺陷。已有官方文档、接口约定或上游测试覆盖的内部行为，直接采用其结论，不另建、不重复执行上游测试。只有本项目的配置、调用或交付可能出错时，才针对该边界做最小集成验证。

| 范围 | MpvKit 需要验证 | 不重复验证 |
| --- | --- | --- |
| 预设与播放偏好 | 按目标版本官方文档核对参数、平台差异和生成文件，确认 MPV 能加载，菜单选择能应用、保存并在重启后恢复 | MPV、FFmpeg、libplacebo 的解码、滤镜、色调映射、画质与性能 |
| 自有脚本与增强组件 | 核对来源、许可、摘要、部署位置及公开接口，验证自有菜单、快捷键、窗口策略和异常恢复 | uosc 自带控件的内部布局与动画、thumbfast 缩略图算法、字体渲染质量 |
| 系统集成与交付 | 验证调用对象、参数、确认与取消、退出码和结果复核，以及本应用的界面、无障碍、安装升级、签名和数据安全 | 包管理器自身的依赖解析、系统授权界面、桌面合成器及驱动实现 |

例如修改 HDR 时，检查按平台生成的 Auto、On、Off 参数以及加载、切换和持久化即可。无需测试显示器亮度、色准、GPU 或显示器组合。上游职责不列入待验收、已知缺口或发布门槛。若用户报告具体异常，先用最小配置定位；确认属于上游后记录受影响版本、复现条件和对本项目的影响，仅为本项目修复或规避的行为补回归。

### 常规提交前检查

`pnpm check:fast` 执行前端构建、前端和 Node 单测、离线预览构建与检查。`pnpm check` 追加下列许可和 Rust 门禁。首次在新环境运行前执行 `cargo fetch --manifest-path src-tauri/Cargo.toml --locked` 备齐离线许可检查所需的跨平台源码。Windows 设 `MPVKIT_REAL_MPV`，Linux 设 `MPVKIT_BROWSER`。

```sh
pnpm build
pnpm test:frontend
node --test scripts/release.test.mjs
node --test scripts/ci-changes.test.mjs
node scripts/collect-app-notices.mjs --check          # Linux 另跑 --linux --check
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --locked --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml --locked
# Windows 通过 MPVKIT_REAL_MPV 指定已核验的 mpv.exe，Linux 默认使用 PATH 中的 mpv
cargo test --manifest-path src-tauri/Cargo.toml --locked discovers_external_subtitles_with_suffixes -- --ignored
```

- 无打包 debug 构建（已先 `pnpm build`）：`pnpm tauri build --debug --no-bundle --config '{"build":{"beforeBuildCommand":""}}'`。
- **离线预览**（输出 `.local/ui-preview/preview.html`，`--serve` 监听 `127.0.0.1:1516`，URL 参数 `?updates=linux`、`updateFailure=download|verify|cancel|install`、`updateUnknown=1`）：
  ```sh
  node docs/preview/build.mjs
  node docs/preview/check.mjs       # Linux 可设 MPVKIT_BROWSER=/path/to/chrome
  ```
- **无窗口 Lua 策略**（不读用户配置）：
  ```sh
  mpv --no-config --load-scripts=no --vo=null --ao=null --idle=yes --script=src-tauri/src/linux_tests/playback-policy.lua
  mpv --no-config --load-scripts=no --vo=null --ao=null --idle=yes --script=src-tauri/src/linux_tests/window-policy.lua
  ```

### 双端原生回归与 WSL Arch 门槛

按受影响的项目功能选用下列入口。纯界面改动无需跑播放器扩展矩阵。遇到同时覆盖自有逻辑和上游内部行为的旧脚本，优先按用例筛选或拆分，只运行项目相关部分。安全事务、许可核验、签名及安装升级检查仍按原触发条件执行。

- **Windows**：构建 debug EXE 后按需使用 `pnpm test:e2e:smoke`、`pnpm test:e2e:ui`。涉及播放集成时从 `scripts/native.test.mjs` 用 `node --test --test-name-pattern="native menus" scripts/native.test.mjs` 等命令选择相关用例。广覆盖入口 `pnpm test:e2e` 和 `pnpm test:e2e:playback` 不作为逐版必跑项（需 `MPVKIT_TEST_ASSETS`、`MPVKIT_CORE_SOURCE`、`MPVKIT_FFMPEG`，不调用真实 WinGet）；NSIS 7 场景探针跑 `node scripts/test-windows-installer.mjs`（仅写 `.local`，不代替隔离 VM 真装/升级验收）。
- **Linux / WSL Arch 发布门槛**：在 WSL Arch 同步源码至原生目录（如 `/tmp/mpvkit-wsl`）跑通全套常规检查、隔离 XDG 根的 `video_associations_require_fresh_preview`（设 `MPVKIT_TEST_MODE=1` 和全新绝对 `MPVKIT_TEST_ROOT`，加 `-- --ignored`）、两项 Lua 策略、`desktop-file-validate packaging/io.github.mpvkit.desktop`、`python3 scripts/test-single-instance.py`、本地打包与校验（`node scripts/release.mjs arch <新输出目录> [executable]`、`namcap`、`MPVKIT_TEST_PACKAGE=... cargo test --manifest-path src-tauri/Cargo.toml --locked packaged_metadata_matches_pacman -- --ignored`、`bash scripts/test-arch-package.sh <pkg.tar.zst>`）及真实 `pacman -U` 首装 / `pacman -Qoq /usr/bin/mpvkit` / 重装 / `pacman -R` 卸载。WSLg 图形回归可设 `MPVKIT_TEST_SOFTWARE_VULKAN=1` + `VK_DRIVER_FILES` 验证安装与自有播放配置集成（`arch_wayland_install_playback_and_uninstall`）。应用界面使用 `node scripts/test-linux-ui.mjs`（含 `GTK_THEME=HighContrast`）。`arch_wayland_extended_window_and_render_matrix` 不作为常规或发布门禁，窗口策略改动只验证自有脚本行为。
- 仅在固定上游组件或 `resources/licenses/*` 改动时执行 4 组 Python 合规测试（Go 许可、helper 重建、滚动条许可、uosc 来源）。
- **显式保留的核验脚本（不得误删）**：`scripts/collect-app-notices.mjs`、`verify-uosc-sources.py`、`verify-uosc-icons.mjs`、`verify-scroll-bar-license.py`、`collect-go-notices.py`、`rebuild-uosc-helper.py`、`inspect-uosc-buildinfo.mjs`、`compare-uosc-links.go`（及各自 `.test.*`）与 `docs/v0.1.0/evidence/*.json`。

## 5. 安装器、CI/CD 与发布规范

- **Windows NSIS 安装器**（`packaging/windows/installer.nsi`，基于 Tauri CLI 2.13.1 官方模板 MIT，上游 SHA-256 `e313b8af98f5359f0008aeff78138e3b29e905537d79a30f4c709eaccecf4c10`，见 [LICENSE.tauri.txt](packaging/windows/LICENSE.tauri.txt)）：用户级直进 `%LOCALAPPDATA%/Programs/MpvKit`（`$PassiveMode=1`，忽略 `/D`），普通安装完成页默认勾选“启动 MpvKit”，`/UPDATE` 或显式 `/P` 不显示完成页，updater `/P /R /ARGS` 自动重启，`/S` 静默、`/R` 保持上游语义，失败/取消/卸载不启动程序。升级 Tauri CLI 时须重新对比模板，不可直接覆盖。
- **Linux 包与更新**：Arch 包安装 `/usr/bin/mpvkit`、`io.github.mpvkit.desktop`（`Exec=mpvkit`，无 `--open`/MIME，GTK `app_id` 为 `io.github.mpvkit`）与图标。应用更新通过固定 GitHub Releases API 按 SemVer 发现，双端验签与 `SHA256SUMS`/API 摘要核对：Windows 一次确认后自动完成下载、验签与安装重启；Linux 核对归属 `mpvkit-bin` 并展示 `pacman -Up` 事务预览，确认后经 `pkexec pacman -U` 安装重启。
- **PR 检查（`.github/workflows/ci.yml`）**：纯文档（`README.md`、`AGENTS.md`、`docs/**/*.md`、`docs/assets/**`）跳过编译；预览代码（`docs/preview/**`）、工作流与许可材料改动执行完整检查；Windows 常规 PR 跑 7 场景 NSIS 页面探针，涉及打包、更新、工作流或版本时用一次性密钥验证首装、重装、卸载及从 0.2.0 和 0.2.1 升级重启。汇总任务 **CI** 必须成功。
- **自动发布与重试（`.github/workflows/release.yml`）**：`main` 推送核对 `package.json`/`tauri.conf.json`/`Cargo.toml` 版本与英文 `docs/v<版本>/notes.md`；tag 不存在时在事件 SHA 创建，不移动既有 tag；创建即 `draft=false`，预发布 `prerelease=true, latest=false`，不以测试密钥发布，Secrets 不入库。双端签名产物（6 项：Windows NSIS + `.sig`、Arch `.pkg.tar.zst` + `.tauri.sig`、`SHA256SUMS`、`latest.json`）通过 `verify-release.mjs gate` 并逐项校验 digest 后公开；失败可在 Actions → Release → `workflow_dispatch` 指定既有 tag 重试。本地打包速查：Windows `pnpm build` 后 `node scripts/build-windows.mjs`；Arch `pnpm tauri build --no-bundle` 后 `node scripts/release.mjs arch <输出目录> [executable]`；汇总 `node scripts/release.mjs manifest <目录>` 与 `node scripts/verify-release.mjs <目录>`。

## 6. 每次交接与协作纪律

- 提交与 PR 用极简英文，开发交接默认中文。
- 主 [README.md](README.md) 与 [docs/presets.md](docs/presets.md) 仅面向产品用户；开发计划、进度、CI/发布证据和未测边界集中记入[开发方案](docs/v0.2.2/plan.md)与[台账](docs/v0.2.2/ledger.md)，不把待实施目标写成已完成，不把历史测试当作本版通过。
- 交付说明须包含：改了什么、为什么、怎样验证、职责范围内尚未验证的部分。代码改动跑通第 4 节对应门禁；纯文档改动检查链接、格式、范围一致性与 `git diff`。
- 不要自动创建多个 agent、工作树或持续自动化，仅在用户明确要求时使用。
