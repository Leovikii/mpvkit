# v0.2.1 开发方案

更新：2026-12-30。基于已发布的 `v0.2.0`（`fb7079f`，预设修订 `5`）完成前后端审计，已实施三个批次的本地开发工作，尚未发布。进展、缺陷追踪与验收状态见[台账](ledger.md)。

## 阶段目标与原则

- **目标**：修复 `v0.2.0` 高频体验问题与代码隐患，消除热点性能瓶颈，简化并复用前后端逻辑与组件，统一并美化 WinUI 3 / Fluent 视觉层次，并将工具链与前后端依赖尽可能升级至最新稳定版（除非存在无法直接解决的冲突）。
- **不变红线**：保留默认配置 + 设置两页窄窗、**Catppuccin Mocha Mauve 紫色系**强调色、Windows Mica / Linux KWin 系统装饰、固定上游 `uosc 5.13.0` 原文与公开接口、四项选中即保存、原生 WinGet/Pacman 交互与安全事务/归属边界；前端设计及修改前必须先调取 `https://mantine.dev/llms.txt` 按索引按需查阅组件用法；文案简洁直白，严禁滥用说明性注释与中点连字符（`·`）。
- **预设修订号**：因 `A1` 改动了生成 `mpv.conf` 的默认行为（`sub-auto=exact` → `sub-auto=fuzzy`），本版将 `PRESET_REVISION` 从 `5` 升至 `6`，使已安装用户可通过页内“预设已更新 → 重新应用配置”按需更新。

---

## 分批改造计划

### 批次 1：核心修复、后端性能与代码简化

| # | 级别 | 位置 | 问题根因 | 最小修复与验证 |
| --- | --- | --- | --- | --- |
| **A1** | P1 | `src-tauri/src/config.rs:L10, L150, L377`、`src-tauri/src/linux_tests.rs:L41`、`docs/preview/sample-config.js:L14`、`AGENTS.md` | 默认 `sub-auto=exact` 仅匹配与视频主文件名完全一致的字幕，不加载带语言/版本后缀的外挂字幕（如 `.JPSC.ass`、`.JPTC.ass`、`.chs.ass`、`.en.srt`；本机 13 集片源已实测复现）。 | 默认改为 `sub-auto=fuzzy`，`PRESET_REVISION` 升至 `6`；同步单测、离线预览与 `AGENTS.md`，并补充真实 MPV 外挂字幕自动发现回归用例。 |
| **A2** | P1 | `src-tauri/src/tasks.rs:L261` | `tasks::execute()` 仍使用 `deploy::acquire(&platform::default_root()?)`，会在应用数据根（`%LOCALAPPDATA%/io.github.mpvkit`）下无故创建 `.mpvkit/owner.json`，与 `updates.rs` / `app_settings.rs` 不一致。 | 改用 `deploy::lock_target(&platform::default_root()?)` 并补单测断言应用数据根不生成 `owner.json`。 |
| **A6** | P2 | `src-tauri/src/commands.rs:L276-L368` | `preview_core` 为 `async fn` 却未进 `spawn_blocking`；`desktop_environment`、`open_default_apps`、`open_repository` 同步运行在主线程（Linux `desktop_environment` 会同步派生 `kreadconfig6` 与 D-Bus）。 | 外部命令、语言与 D-Bus 查询移入 `spawn_blocking`。Linux 在 GLib 主上下文读取 GTK 主题和高对比设置，应用外观时复用 Portal 结果。 |
| **P1** | 高 | `src-tauri/src/setup.rs:L46-L116` | 1) 单次 `setup::status()` 调用 3 次 `player_path` 与 2 次 `config_location`；2) 每次获焦刷新均对 26.1 MB 字体文件全量重算 SHA-256。 | 复用单次路径探测结果；为只读状态检查增加按 `(path, len, mtime)` 索引的单项字体哈希缓存（**写事务与持锁复核保持强制全量真实哈希**）。 |
| **P2** | 高 | `src/App.tsx:L156-L165`、`src-tauri/src/config/portable.rs:L114-L167`、`src-tauri/src/setup.rs:L279-L300` | 点击“保存配置”串行调 `preview_configuration` + `preview_settings`，导致 `generate_inner` 执行 2 次、`fingerprint()` 执行 5 次。 | 保存时单次 IPC 返回配置详情和部署计划。保存、安装与重新应用分别只生成一次配置，复用同一份字节，保留前后指纹及执行前复核。 |
| **P3** | 中 | `src-tauri/src/components.rs:L122, L472-L488` | `planned_files()` 每次调用重复 `serde_json::from_str` 解析 `component-files.json`；多组件下载未复用 `reqwest::blocking::Client`。 | `component-files.json` 改用 `OnceLock` 缓存；`selected_payloads` 内复用同一个 HTTP Client。 |
| **P4** | 中 | `src-tauri/src/preferences.rs:L65-L96` | `--save-playback` 保存时重复读取 `settings.json` 与 `deploy::status()` 3 次以上。 | 复用已读 `State` 与 `manifest`，移除执行前冗余的第二次 `deploy::status()`。 |
| **C4** | 清理 | `src-tauri/src/config/portable.rs:L56, L261-L271` | `editable()` 残留无意义的 `path.strip_prefix("")` 历史兼容包装；`generate_inner` 为 `profile_keys` 逐行分配 `String`。 | 直接匹配 `path`；改用 `profiles()[...].contains_key(key)` 零分配查询。 |
| **C5** | 简化 | `src-tauri/src/commands.rs` | 15+ 处重复的 `Mutex::lock` 与 `spawn_blocking` 错误映射样板。 | 提取 `lock()` 与 `blocking()` 两个极简 helper 收口样板代码。 |
| **C6** | 去重 | `src-tauri/src/mpv.rs:L170-L200, L284, L312-L345` | `#[cfg(test)] inspect()` 复制 `inspect_managed()` 近 30 行逻辑；`verify_managed_options()` 循环内 `format!("--{key}")` 分配。 | 抽取 `probe_version_and_options()` 共用；`available` 存去前缀 `&str` 零分配查找。 |

> **A1 已知边界（接受）**：`sub-auto=fuzzy` 在同目录存在前缀包含关系的短文件名视频与字幕（如 `01.mkv` 与 `01_SP.ass`）时会将其列为候选轨；不新增自定义 Lua 匹配脚本，不改动 `slang` 或自动解压 `[Fonts].7z`。

---

### 批次 2：前端缺陷修复、组件复用与视觉美化

| # | 级别 | 位置 | 问题根因 / 优化点 | 方案与验证 |
| --- | --- | --- | --- | --- |
| **A3** | P1 | `src/App.tsx:L66, L325-L326, L344-L345` | 退出弹窗与任务弹窗漏设 `radius={8}`（吃 `defaultRadius: 4`，违反“弹窗 8px”规范）；6 个 `Button` 漏写 `type="button"`。 | 在 `createTheme` 中通过 `Modal.extend({ defaultProps: { radius: 8, centered: true } })` 统一约束，并补齐所有 `Button` 的 `type="button"`。 |
| **A4** | P1 | `src/app-updates.tsx:L28-L37` | 3 秒自动检查在任务弹窗打开期间完成后仍 `setShown(true)`，关闭任务弹窗后会突然弹出更新弹窗打断操作。 | 自动检查若当前 `blocked` 仅更新状态文案，不自动强弹 Modal。 |
| **A5** | P1 | `src/App.tsx:L337` | 任务弹窗内点击 `getWinget` 调用 `run()` 会清掉 `error` 且留下空白死弹窗。 | 打开商店链接改用独立轻量调用，不清空弹窗当前错误状态。 |
| **A7** | P2 | `src/App.tsx:L326`、`src/app-updates.tsx:L85` | 任务完成态与错误态隐藏右上角关闭按钮，与 `closeOnEscape`/`closeOnClickOutside` 预期不一致。 | 仅在 `busy`/`running` 时禁用关闭按钮，完成与错误态保持关闭按钮可用。 |
| **P5** | 低 | `src/App.tsx:L69, L141` | 每次渲染重复计算 `JSON.stringify(draft) !== savedDraft` 两次。 | 提炼单一 `dirty`（`useMemo`）复用。 |
| **C1** | 复用 | `src/App.tsx:L242`、`src/app-updates.tsx:L73-L83` | `App.tsx` 内联 `row()`，`app-updates.tsx` 手写两遍 `.setting-row`。 | 抽取共享 `SettingRow` 组件，统一布局、截断与 `aria-labelledby`。 |
| **C2** | 复用 | `src/App.tsx:L326-L348`、`src/app-updates.tsx:L85-L109`、`src/style.css` | 任务弹窗与更新弹窗结构完全平行，却维护两套独立 classNames 与样式且字号/padding/圆角漂移。 | 抽取共享 `ActionModal` 组件（固定 Header + `ScrollArea.Autosize` 正文 + 固定 `.task-footer`），删除 `.update-dialog-*` 平行 CSS。 |
| **C3** | 清理 | `src/style.css` | 多处重复选择器（`body`、`.row-control`、暗色与 `forced-colors`）及硬编码透明黑/白。 | 顶部集中声明语义 CSS 变量（`--surface-card`、`--surface-code`、`--border-subtle`），合并重复规则。 |
| **C7** | 整理 | `src/i18n.ts` | 空行杂乱且 `errorKey()` 中 `includes("path")` 过宽。 | 按模块分组整理键，`errorKey()` 优先精确匹配。 |
| **V1–V5** | 视觉 | `src/App.tsx`、`src/app-updates.tsx`、`src/style.css`、`docs/preview/` | 1) 宽窗内容左偏；2) Mica/Blur 下纯色卡片与透明底栏对比生硬；3) 暗色模式下 `pre` 背景几乎不可见；4) 增强组件状态纯文本层次偏弱；5) 更新弹窗版本号与标题排版不统一。 | 1) `.page-padding > *` 与 `.save-bar` 内部 `max-width: 720px; margin-inline: auto` 居中；2) `data-material="true"` 下卡片与底栏启用半透明 Fluent 层次（非材质/高对比保留纯色与 `Canvas`）；3) 修复暗色 `pre` 表面+边框+圆角；4) 播放增强状态改用 Mantine `Badge`（`variant="light"` + 文字，高对比回退系统色）；5) 统一弹窗标题 `18px/600`、内边距与版本胶囊展示。同步更新 `docs/preview/` 并跑通全矩阵离线检查。 |
| **V6** | 配色 | `src/brand.ts`、`src/App.tsx` | 原 `#A84BD6` 饱和度偏硬，未针对暗色/浅色双模式做自适应明度映射。 | 换用 **Catppuccin Mocha Mauve 紫色系**：构建 Mauve 10 级 `brand` 色阶，在 `createTheme` 中设 `autoContrast: true` 与 `primaryShade: { light: 6, dark: 4 }`（暗色主强调 Mocha Mauve `#CBA6F7`，浅色主强调同族 Latte Mauve `#8839EF`），兼顾暗色柔和质感与浅色 WCAG AA 对比度。 |
| **V7** | 文案与排版 | `src/App.tsx`、`src/app-updates.tsx`、`src/i18n.ts` | 1) 存在 6 处使用中点连字符（`·`）拼接版本、状态、来源、时间或完成项；2) 部分提示语偏冗长、带说明性注释腔。 | 全局清除全部 `·` 连字符，改为标题 + `Badge` + 图标 + `Group` 间距结构化呈现（如组件名旁放版本 `Badge`、右侧放状态 `Badge`、完成项用 `Badge` 组展示）；精简 `i18n.ts` 冗长文案为简洁直白表达（保留所有安全/不可逆提醒事实）。 |

---

### 批次 3：依赖全量升级与发布收尾

- **升级策略**：**所有工具链与前后端依赖尽可能升级至最新稳定版，除非存在无法直接解决的编译、类型、运行时或生态冲突**（若遇阻断冲突则在[台账](ledger.md)记录具体原因并保留原稳定版本）。
- **原定升级清单（以实拉 npm / crates.io 锁文件为准）**：
  - **工具链**：Rust `1.98.1 → 1.101.0`（同步 `rust-toolchain.toml`、`Cargo.toml`、`AGENTS.md` 与 CI 工作流）；核对 Node 24 LTS / pnpm 11 最新稳定补丁。
  - **Tauri 前后端全家桶**：`tauri` (`2.12.4 → 2.13.1`)、`tauri-build` (`2.7.3 → 2.8.1`)、`tauri-plugin-updater` (`2.11.0 → 2.14.1`)、`tauri-plugin-single-instance` (`2.5.4 → 2.5.x` 最新)、`@tauri-apps/api` (`2.12.4 → 2.13.0`)、`@tauri-apps/cli` (`2.12.3 → 2.13.1`，**必做：重新比对 `packaging/windows/installer.nsi` 上游模板及 SHA-256**)。
  - **前端依赖**：`@mantine/core` & `@mantine/hooks` (`9.7.3 → 9.9.3`)、`vite` (`8.3.4 → 8.4.6`)、`playwright` (`1.62.1 → 1.66.1`)、`typescript` (`5.9.3 → 7.1.2`，实测兼容性，无冲突即保留)、`react`/`react-dom` (`19.3.1` 检查最新补丁)。
  - **Rust 依赖**：`zip` (`8.6.0 → 9.10.1`，实测 API 与 feature 兼容)、`sha2` (`0.10.9 → 0.11.3`，实测兼容与依赖树)、`reqwest` / `windows-sys` / `tempfile` / `libc` / `wayland-client` / `wayland-protocols` / `semver` / `serde` / `serde_json` 均更新至最新稳定兼容版。
  - **上游播放增强组件**：2026-12-30 已核对，`uosc 5.13.0` 与 `LXGW WenKai Screen 1.530` 无更新，`thumbfast` 仅 1 处注释拼写提交（`330d25f`），**本版不做更新**。
  - **升级必做联动**：重新运行 `node scripts/collect-app-notices.mjs`（Windows 与 Linux）刷新双端 `resources/app-dependency-inventory*.json` 并通过 `--check`；同步更新 [AGENTS.md](../../AGENTS.md) 中的固定工具链版本号。
- **发布收尾**：
  - 升版 `package.json`、`src-tauri/tauri.conf.json`、`src-tauri/Cargo.toml`、`packaging/arch/PKGBUILD`、`docs/preview/preview.jsx` 至 `0.2.1`。
  - 新建英文 `docs/v0.2.1/notes.md`（说明外挂字幕自动加载改进、性能与界面升级，提示已安装用户可“重新应用配置”获取新预设），移除旧 `docs/v0.2.0/notes.md`，同步用户向 `README.md`。
  - 经 PR CI → `main` 自动发布与六项匿名核验完成发布，保留全部既有标签（`v0.2.0` / `fb7079f`、`v0.2.0-rc.1` / `c0a43f1`）。

### 二次审计与设计收口项（S1–S8）

本轮已确认一并实施 S3 与 S4。下表保留审计时的现象和行号，当前实现与验收结果见[台账](ledger.md)。

| # | 级别 | 位置 | 问题描述 | 建议修复 |
| --- | --- | --- | --- | --- |
| **S1** | P2 | `src/App.tsx:L68, L247-L249, L282`、`src/app-updates.tsx:L76` | 全站 `Badge` 语义、布局与圆角不统一：设置页 MPV 核心行与“应用更新”行给当前版本号用了 `brand` 紫色 `Badge` 且掉到标题下方独立占行（MPV 状态词仍是普通灰字），与配置页“播放增强”及更新弹窗相反；组件来源折叠项 `thumbfast` 直接展示完整 40 位 commit hash；`Badge` 默认 `radius="xl"`（全圆药丸）与 `fw={700}` 与全页 Fluent `4px` 圆角和轻量排版不协调。 | 在 `createTheme` 设 `Badge.extend({ defaultProps: { radius: "sm", fw: 500 } })`；当前版本号（MPV、应用当前版本、增强组件版本）统一用 `color="gray"` 并放在标题同行右侧（`thumbfast` 截 7 位或放 `code`）；状态（已就绪/需要修复）与待升级新版本才用 `brand`/`orange`/`gray` `Badge`。 |
| **S2** | P2 | `src/app-updates.tsx:L93, L97`、`src/style.css:L56` | 更新弹窗内 `releaseNotes` / `installationPreview` 标题仍为 `fw={500}`（组标题规范为 `fw={600}`）；`.update-notes` 重复写了 `border: 1px solid var(--mantine-color-default-border)`，与通用 `pre` 的 `--border-subtle` 不一致。 | 改为 `fw={600}`，移除 `.update-notes` 重复的 `border`/`border-radius` 声明。 |
| **S3** | P2 | `src/App.tsx:L119`、`src-tauri/src/commands.rs:L332` | 15 秒定时器调用 `update()` 同时执行 `desktop_environment()` + `apply_appearance()`，在 Linux 后台每 15 秒会额外派生 2 次 `kreadconfig6` 查系统语言（不阻塞主线程但偏冗余）。 | 已确认。启动与获焦查询语言，15 秒轮询跳过语言探测。Linux 继续在后台刷新 portal，GTK 读取保留在主线程。 |
| **S4** | P2 | `src/i18n.ts:L63-L108` | 虽已清除全部 `·` 中点连字符，但 `overwriteHint`、`wingetFailure`、`uninstallCoreHint`、`manualConfig` 等少量提示句仍偏长。 | 已确认。同步精简中英文提示，保留覆盖范围、无备份、授权及对其他程序的影响。 |
| **S5** | P1 | `src/style.css`（暗色模式 `brand-light` 与 `gray-light` 变量） | Mantine 9.9.3 暗色模式下默认生成 `darken(brand[9], 0.5)`（发黑深紫 `#280d4a`）与 `darken(gray[9], 0.5)`（纯黑）配刺眼白字，导致紫色状态标签和灰色版本标签均严重偏离 Catppuccin Mocha 柔和通透的设计预想（已在 2026-12-30 截图复核）。 | 在 `[data-mantine-color-scheme='dark']` 下同时覆写 `--mantine-color-brand-light: rgba(203, 166, 247, 0.14)`、`--mantine-color-brand-light-hover: rgba(203, 166, 247, 0.20)`、`--mantine-color-brand-light-color: #CBA6F7`，以及 `--mantine-color-gray-light: rgba(255, 255, 255, 0.08)`、`--mantine-color-gray-light-hover: rgba(255, 255, 255, 0.12)`、`--mantine-color-gray-light-color: #c9c9c9`（高对比模式仍回退 `Canvas`/`CanvasText`）。 |
| **S6** | P1 | `src/App.tsx:L302-L312` | 右上角设置按钮使用手写折线齿轮 SVG，形态怪异且孤立贴边，与左侧 `28px` 粗体标题失衡。 | 替换为标准圆滑齿轮 SVG，改为轻量文字按钮 `Button variant="subtle" color="gray" leftSection={<GearIcon />}` 显示“设置”；设置页左上角返回箭头同步改用标准圆滑 SVG + `ActionIcon size="lg" color="gray"`。 |
| **S7** | P1 | `src/App.tsx:L245-L256, L287-L291` | MPV 管理仅 3 项操作却套了 `Menu` 下拉菜单，多一次点击且展开会遮挡下方“检查更新”按钮；设置页底部“打开日志文件夹”与仓库按钮孤立悬浮。 | 删除 `Menu` 下拉，MPV 卡片未安装仅显示“安装”，已安装直接并列“更新”、“默认应用”、“卸载”（轻量红字 `variant="subtle" color="red"`）；后端日志机制保持不变，底部日志与 GitHub 按钮带极简图标并规整对齐至卡片宽。 |
| **S8** | P1 | `src/App.tsx`、`src/app-updates.tsx`、`docs/preview/`、`scripts/native-v016.test.mjs` | 交互存在冗余步骤与弹窗信息过载：1) MPV 安装/更新前多一层空壳确认弹窗（包管理器终端自己还要交互确认）；2) 保存配置预览弹窗直接铺开完整 `mpv.conf` 全文；3) Windows 应用更新需“下载 → 再点安装”两步点击。 | 1) MPV `安装`/`更新` 跳过前置确认直接拉起终端并在弹窗展示进度与结果，仅 `卸载核心` 保留前置确认；2) 保存配置预览首屏仅展示路径与变更摘要，将“查看配置文件内容”默认收进 `Fold` 折叠区；3) Windows 应用更新合并为一次确认自动完成下载、验签与安装重启（Linux 保留 `pacman -Up` 事务预览后确认）。同步更新离线预览与前端/E2E 断言。 |

### 主操作按钮对比度补充（已确认方案 A）

深色模式下，白字配浅紫底的默认对比度仅 2.03:1。通过 Mantine 主题统一设置品牌色实心按钮的字色为 #1E1E2E，保留默认底色 #CBA6F7，悬停使用 #DABEFA。保持浅色、次要按钮、危险操作与系统强制颜色的原有行为。验收覆盖首页、确认弹窗和应用更新。

---

## 兼容性收口（已确认）

- K1–K2 移除独立配置预览 IPC 与旧双阶段草稿接口。安装前从安装计划核对内容，保存使用一次预览，保留指纹、只读与过期测试。
- K3–K4 移除总是为空的顶层 retained 及包装，保留逐文件标记。业务回归改走完整配置根删除，保留底层事务、过期保护和独立核心卸载测试。
- K5–K7 仅暴露专用恢复命令，预览夹具同步删除旧分支，前端按部署类型检查冲突。
- 保留 K8–K11（schema 4 缺省值、NSIS 模板兼容逻辑及旧 FFmpeg 摘要），不改变 schema 和预设修订。
- 防降级要求：修订 5 可确认升级至 6，6 可正常使用。高于 6 时提示更新管理器，拒绝保存、修复、重应用和播放菜单写回，执行前记录被替换仍须拒绝。保留只读检查、恢复、明确确认的完整卸载和系统核心管理。

## 验证门禁与接手顺序

- 代码改动需全量通过：`pnpm build`、`pnpm test:frontend`、`node --test scripts/release.test.mjs`、`node --test scripts/ci-changes.test.mjs`、`node scripts/collect-app-notices.mjs --check`（及 `--linux --check`）、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test --locked`、`node docs/preview/build.mjs`、`node docs/preview/check.mjs`，以及[全局规范](../../AGENTS.md#4-开发测试与验收入口)中的双端原生回归与 WSL Arch 发布门槛。
- 后续 agent 接手：先读本方案、[台账](ledger.md)与[全局规范](../../AGENTS.md)，核对 `git status` 与授权批次后逐批实施，并在[台账](ledger.md)记录实测命令、版本升级冲突裁定与未测边界。
