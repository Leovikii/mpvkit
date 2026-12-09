# 本地开发与测试入口

更新：2026-12-07。固定工具链：**Rust 1.98.1**（`rust-toolchain.toml`）、**Node 24.19.0**、**pnpm 11.25.0**、**Tauri CLI 2.12.3**、**Mantine 9.7.3**。常规测试始终使用全新临时隔离根，不得改动开发者真实配置、注册表或默认播放器。

## 常规提交前检查

```sh
pnpm build
pnpm test:frontend
node --test scripts/release.test.mjs
node --test scripts/ci-changes.test.mjs
node scripts/collect-app-notices.mjs --check          # Linux 另跑 --linux --check
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --locked --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml --locked
```

- 如需构建无打包 debug 程序且已先执行 `pnpm build`：`pnpm tauri build --debug --no-bundle --config '{"build":{"beforeBuildCommand":""}}'`。
- 纯文档改动仅核对本地 Markdown 链接、编码/LF、范围一致性与 `git diff --check`。

## 离线预览与 Lua 策略（无系统写入）

```sh
# 离线 UI 预览（双语、深浅/高对比、480/560/720、200% 字号、动效）
node docs/preview/build.mjs
node docs/preview/check.mjs       # Linux 可设 MPVKIT_BROWSER=/path/to/chrome

# 无窗口验证实际 Lua 策略（需目标 MPV，不读用户配置）
mpv --no-config --load-scripts=no --vo=null --ao=null --idle=yes --script=src-tauri/src/linux_tests/playback-policy.lua
mpv --no-config --load-scripts=no --vo=null --ao=null --idle=yes --script=src-tauri/src/linux_tests/window-policy.lua
```

## Windows 原生回归与 NSIS 探针

- 构建 debug EXE 后运行 `pnpm test:e2e`（或快速两页 `pnpm test:e2e:smoke`），脚本为 `scripts/native-v016.test.mjs`（辅助脚本：`test-process.ps1`、`test-media-preferences.mjs`、`make-media-fixtures.mjs`、`test-window.ps1`）。须显式提供 `MPVKIT_TEST_ASSETS`、已核验 `MPVKIT_CORE_SOURCE` 与 `MPVKIT_FFMPEG`，包管理器使用本地 Rust fixture，不执行真实 WinGet。
- NSIS 完成页探针：`node scripts/test-windows-installer.mjs`，从真实 `installer.nsi` 提取初始化/完成页/收尾并验证 7 场景，仅写 `.local`，不代替隔离 VM 真实首装/升级/卸载与 `updater` 自动重启验收。

## Linux 单实例、原生 UI 与 Arch 包验收

```sh
# 1. 单实例与无总线拒绝（私有 D-Bus 会话 + /tmp 隔离根）
python3 scripts/test-single-instance.py
desktop-file-validate packaging/io.github.mpvkit.desktop

# 2. KDE Wayland MPV 播放与增强回归（需真实图形会话、固定资产与合成视频）
GDK_BACKEND=wayland MPVKIT_TEST_MODE=1 MPVKIT_TEST_ROOT=/tmp/mpvkit-linux-run \
MPVKIT_TEST_ASSETS="$PWD/.local/linux-v018/assets" MPVKIT_TEST_EXECUTABLE="$PWD/src-tauri/target/debug/mpvkit" \
MPVKIT_TEST_VIDEO="$PWD/.local/linux-v018/synthetic.mp4" \
cargo test --manifest-path src-tauri/Cargo.toml --locked arch_wayland_install_playback_and_uninstall -- --ignored --nocapture

# 扩展窗口/渲染矩阵（改窗口/Lua/渲染配置时跑）
# 同上参数运行 arch_wayland_extended_window_and_render_matrix -- --ignored --nocapture

# 3. 原生 GTK/WebKit UI 与 KWin SSD 检查
node scripts/test-linux-ui.mjs    # 用内嵌前端的 debug 构建，高对比另跑 GTK_THEME=HighContrast
```

WSLg 可在测试进程中设置 `MPVKIT_TEST_SOFTWARE_VULKAN=1`，并通过 `VK_DRIVER_FILES` 选择本地软件 Vulkan ICD，以验证播放与队列逻辑。实体硬解和 HDR 仍需硬件测试。
GTK/WebKit 用例在 WSLg 检查实色和应用流程。KWin 环境另检查最小尺寸、服务端装饰和截图。

- **Arch 本地包与元数据检查**：非 root 运行 `node scripts/release.mjs arch <新输出目录> [executable]`，再跑 `MPVKIT_TEST_PACKAGE=... cargo test ... packaged_metadata_matches_pacman -- --ignored` 与 `bash scripts/test-arch-package.sh <pkg.tar.zst>`；仅 `makepkg` 打包与 `-dd/--noscriptlet` 载荷验收，不代替真实 Polkit 授权与跨版本升级。

## WSL Arch 发布验收入口

当前无 Linux 物理机环境，Linux 平台在 WSL Arch（`archlinux`）同步源码到 Linux 原生目录（如 `/tmp/mpvkit-wsl`）跑通以下检查，即达到正式发布验收门槛：

- 全套构建与静态检查：`pnpm install --frozen-lockfile`、`pnpm build`、`pnpm test:frontend`、`node --test scripts/release.test.mjs`、`node --test scripts/ci-changes.test.mjs`、4 项 Python 合规测试、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test --locked`、`collect-app-notices.mjs --check`（Windows/Linux）。
- Lua 无窗口策略验证：`playback-policy.lua`、`window-policy.lua`（目标 `/usr/bin/mpv`）。
- Linux ELF 与真实 Pacman 包验收：`cargo build --locked`、`desktop-file-validate`、D-Bus 单实例（`scripts/test-single-instance.py`）、`makepkg` + `namcap` + `packaged_metadata_matches_pacman` + `test-arch-package.sh`，以及真实 `pacman -U` 安装 / `pacman -Qoq /usr/bin/mpvkit` / 同版重装 / `pacman -R` 卸载。
- 无物理机已知边界（不阻断发布）：KWin SSD / `ext_background_effect_v1` 模糊、真实 KDE Polkit 图形授权弹窗、真实 Vulkan 硬解与 HDR 输出。

## 来源与合规核验脚本（显式保留，不得误删）

- `scripts/collect-app-notices.mjs`（依赖清单/原文生成与 `--check`）
- `scripts/verify-uosc-sources.py`、`scripts/verify-uosc-icons.mjs`、`scripts/verify-scroll-bar-license.py`、`scripts/collect-go-notices.py`
- `scripts/rebuild-uosc-helper.py`、`scripts/inspect-uosc-buildinfo.mjs`、`scripts/compare-uosc-links.go`（及各自 `.test.*`）
