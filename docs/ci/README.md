# CI/CD 与分发

工作流定义位于 [.github/workflows](../../.github/workflows)；当前基线与发布资产记录见[v0.2.0 台账](../v0.2.0/ledger.md)。

## PR 检查（`ci.yml`）

- 触发于目标 `main` 的 PR 与 `merge_group`；仅纯文档（`README.md`、`AGENTS.md`、`docs/**/*.md`、`docs/vendor/**`）跳过编译，工作流、预览代码（`docs/preview/**`）与许可材料改动仍执行完整检查。汇总任务 **CI** 必须成功。
- 前端构建一次，Windows 与 Arch（容器固定镜像摘要）共用 `dist` 执行 `fmt`/`clippy`/`test`；Arch 额外构建 debug ELF、`makepkg`、`packaged_metadata_matches_pacman` 与 `test-arch-package.sh`（`-dd/--noscriptlet`）。
- v0.2.0 的 Windows PR 检查用一次性密钥构建安装器，在 GitHub runner 验证首装、重装、卸载及更新重启。正式发布构建用正式签名包复跑这套验证，成功后才上传发布资产。

## 自动发布与重试（`release.yml`）

1. `main` 推送核对 `package.json`/`tauri.conf.json`/`Cargo.toml` 版本与英文 `docs/v<版本>/notes.md`；tag 不存在时在事件 SHA 创建，绝不移动既有 tag。
2. 双端正式构建与签名汇总 6 项资产：Windows NSIS + `.sig`、Arch `.pkg.tar.zst` + `.tauri.sig`（Minisign 格式，避免被 Pacman 当作 OpenPGP）、`SHA256SUMS` 与 `latest.json`。
3. 通过 REST 创建公开 Release（从创建起 `draft=false`，预发布 `prerelease=true, latest=false`），先上传包/签名/摘要并逐项校验 GitHub digest，最后上传 `latest.json`。
4. 失败可在 Actions → Release → `workflow_dispatch` 指定既有 tag 重试（`release` 重建，`publish` 可复用 `publish-assets` 或补传缺项）。
5. 构建环境使用 `release-build` / `release-publish` 隔离的 `TAURI_SIGNING_PRIVATE_KEY` 与 `MPVKIT_UPDATER_PUBLIC_KEY`，私钥不入库；`verify-release.mjs gate` 检查无 `missingMaterials`。

## 本地构建速查

- Windows：`pnpm build` 后配置签名环境并运行 `node scripts/build-windows.mjs`（模板见[安装器说明](../../packaging/windows/README.md)）。
- Arch：注入公钥后 `pnpm tauri build --no-bundle`，非 root 运行 `node scripts/release.mjs arch <新输出目录> [executable]`。
- 汇总与校验：`node scripts/release.mjs manifest <目录>`，`node scripts/verify-release.mjs <目录>`。
