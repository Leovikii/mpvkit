use crate::{
    deploy::{self, Payload},
    error::{AppError, Result},
};
use serde::Serialize;
use std::{
    collections::BTreeSet,
    io::{Cursor, Read},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

const MAX_ARCHIVE: u64 = 64 * 1024 * 1024;
const MAX_FILE: u64 = 256 * 1024 * 1024;
const MAX_EXPANDED: u64 = 512 * 1024 * 1024;
const MAX_ENTRIES: usize = 2048;

fn error(code: &'static str, message: &'static str) -> AppError {
    AppError::new(code, message, "components")
}
fn check_cancel(cancel: &AtomicBool) -> Result<()> {
    if cancel.load(Ordering::Relaxed) {
        Err(error("cancelled", "获取已取消，安装目录未改变。"))
    } else {
        Ok(())
    }
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Zip,
    Raw,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Asset {
    pub id: &'static str,
    pub version: &'static str,
    pub project: &'static str,
    pub url: &'static str,
    pub size: u64,
    pub sha256: &'static str,
    pub format: Format,
}

#[cfg(target_os = "windows")]
pub const CATALOG: &str = include_str!("../../resources/catalog.json");
#[cfg(target_os = "linux")]
pub const CATALOG: &str = include_str!("../../resources/catalog-linux.json");

#[cfg(target_os = "windows")]
pub const SOURCE_MATERIALS: &str = include_str!("../../resources/source-materials.json");
#[cfg(target_os = "linux")]
pub const SOURCE_MATERIALS: &str = include_str!("../../resources/source-materials-linux.json");

// A fixed research baseline, not a claim of release readiness. No remote catalog is loaded.
pub const ASSETS: &[Asset] = &[
    Asset {
        id: "uosc",
        version: "5.13.0",
        project: "https://github.com/tomasklaen/uosc",
        url: "https://github.com/tomasklaen/uosc/releases/download/5.13.0/uosc.zip",
        size: 8_163_987,
        sha256: "4be9da3289285300fa374496c3f1bfd7bb20ac08e890d25bd5a06b28eebe4882",
        format: Format::Zip,
    },
    Asset {
        id: "thumbfast",
        version: "3b02f84d6f1fd2fd94110357e06b989883420a8c",
        project: "https://github.com/po5/thumbfast",
        url: "https://raw.githubusercontent.com/po5/thumbfast/3b02f84d6f1fd2fd94110357e06b989883420a8c/thumbfast.lua",
        size: 32_693,
        sha256: "6f695a6ca40e0e34be11f67d64f184be34aebd104747420b84bd6e0af7464212",
        format: Format::Raw,
    },
    Asset {
        id: "subtitle-font",
        version: "1.530",
        project: "https://github.com/lxgw/LxgwWenKai-Screen",
        url: "https://github.com/lxgw/LxgwWenKai-Screen/releases/download/v1.530/LXGWWenKaiScreen.ttf",
        size: 26_095_590,
        sha256: "abd13364163e3cd84372b333f2fdcee9efb848634668f1c0ce5788dcd059ee61",
        format: Format::Raw,
    },
];

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub component: String,
    pub phase: &'static str,
    pub received: u64,
    pub total: u64,
}

fn allowed_url(url: &reqwest::Url) -> bool {
    url.scheme() == "https"
        && url.username().is_empty()
        && url.password().is_none()
        && url.port_or_known_default() == Some(443)
        && matches!(
            url.host_str(),
            Some(
                "github.com"
                    | "release-assets.githubusercontent.com"
                    | "raw.githubusercontent.com"
                    | "objects.githubusercontent.com"
            )
        )
}

fn download(
    client: &mut Option<reqwest::blocking::Client>,
    asset: &Asset,
    cancel: &AtomicBool,
    progress: &mut impl FnMut(Progress),
) -> Result<Vec<u8>> {
    check_cancel(cancel)?;
    let url =
        reqwest::Url::parse(asset.url).map_err(|_| error("source_invalid", "组件来源无效。"))?;
    if !allowed_url(&url) || asset.size > MAX_ARCHIVE {
        return Err(error("source_invalid", "组件来源或大小不受支持。"));
    }
    let client = match client {
        Some(client) => client,
        None => client.insert(
            client_builder(Duration::from_secs(600), Duration::from_secs(60))
                .build()
                .map_err(|_| error("network_unavailable", "无法初始化安全下载。"))?,
        ),
    };
    let response = client
        .get(url)
        .send()
        .map_err(|_| error("download_failed", "下载失败或超时，请检查网络后重试。"))?;
    check_cancel(cancel)?;
    let mut response = response
        .error_for_status()
        .map_err(|_| error("download_status", "固定来源返回下载错误。"))?;
    if response.content_length().is_some_and(|s| s != asset.size) {
        return Err(error("asset_size", "下载长度与固定清单不符。"));
    }
    let bytes = receive(&mut response, asset.size, cancel, |received| {
        progress(Progress {
            component: asset.id.into(),
            phase: "download",
            received,
            total: asset.size,
        })
    })?;
    verify(asset, &bytes)?;
    Ok(bytes)
}

fn client_builder(total: Duration, stall: Duration) -> reqwest::blocking::ClientBuilder {
    // The async builder bounds the whole body; the blocking timeout bounds each read.
    reqwest::blocking::ClientBuilder::from(
        reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(10))
            .timeout(total)
            .redirect(reqwest::redirect::Policy::custom(|attempt| {
                if attempt.previous().len() >= 5 || !allowed_url(attempt.url()) {
                    attempt.error("untrusted redirect")
                } else {
                    attempt.follow()
                }
            }))
            .user_agent(concat!("MpvKit/", env!("CARGO_PKG_VERSION"))),
    )
    .timeout(stall)
}

fn receive(
    reader: &mut dyn Read,
    expected: u64,
    cancel: &AtomicBool,
    mut progress: impl FnMut(u64),
) -> Result<Vec<u8>> {
    if expected > MAX_ARCHIVE {
        return Err(error("asset_size", "下载大小超过限制。"));
    }
    let mut bytes = Vec::new();
    let mut buffer = [0; 65536];
    let mut last_percent = None;
    let mut last_emit = Instant::now();
    loop {
        check_cancel(cancel)?;
        let n = reader
            .read(&mut buffer)
            .map_err(|_| error("download_failed", "下载中断或超时，安装目录未改变。"))?;
        if n == 0 {
            break;
        }
        if bytes.len() as u64 + n as u64 > expected {
            return Err(error("asset_size", "下载超过固定大小限制。"));
        }
        bytes.extend_from_slice(&buffer[..n]);
        let received = bytes.len() as u64;
        let percent = (expected > 0).then(|| (received.saturating_mul(100) / expected).min(100));
        if received == expected
            || last_percent.is_none()
            || last_percent != percent
            || last_emit.elapsed() >= Duration::from_millis(80)
        {
            last_percent = percent;
            last_emit = Instant::now();
            progress(received);
        }
    }
    check_cancel(cancel)?;
    if bytes.len() as u64 != expected {
        return Err(error("asset_size", "下载不完整，安装目录未改变。"));
    }
    Ok(bytes)
}

pub fn verify(asset: &Asset, bytes: &[u8]) -> Result<()> {
    if bytes.len() as u64 != asset.size || asset.size > MAX_ARCHIVE {
        return Err(error("asset_size", "组件大小与固定清单不符。"));
    }
    if deploy::hash_bytes(bytes) != asset.sha256 {
        return Err(error("asset_hash", "组件 SHA-256 不匹配，已拒绝使用。"));
    }
    Ok(())
}

struct Boundary {
    paths: BTreeSet<String>,
    files: BTreeSet<String>,
    expanded: u64,
}
impl Boundary {
    fn new() -> Self {
        Self {
            paths: BTreeSet::new(),
            files: BTreeSet::new(),
            expanded: 0,
        }
    }
    fn entry(&mut self, name: &str, directory: bool, size: u64, special: bool) -> Result<()> {
        let path = if directory {
            name.strip_suffix('/').unwrap_or(name)
        } else {
            name
        };
        deploy::validate_relative(path)?;
        let key = path.to_lowercase();
        if special || key.split('/').any(|p| p == ".mpvkit") {
            return Err(error("archive_link", "归档含链接、特殊文件或保留路径。"));
        }
        if !self.paths.insert(key.clone()) {
            return Err(error("archive_duplicate", "归档含重复或大小写冲突路径。"));
        }
        for (position, _) in key.match_indices('/') {
            if self.files.contains(&key[..position]) {
                return Err(error("archive_collision", "归档文件与目录路径冲突。"));
            }
        }
        if !directory {
            if self
                .paths
                .iter()
                .any(|p| p.starts_with(&(key.clone() + "/")))
            {
                return Err(error("archive_collision", "归档文件与目录路径冲突。"));
            }
            self.files.insert(key);
        }
        self.expanded = self
            .expanded
            .checked_add(size)
            .ok_or_else(|| error("archive_limit", "归档展开大小超过限制。"))?;
        if self.paths.len() > MAX_ENTRIES
            || size > MAX_FILE
            || self.expanded > MAX_EXPANDED
            || (directory && size != 0)
        {
            return Err(error("archive_limit", "归档条目数或展开大小超过限制。"));
        }
        Ok(())
    }
}

fn destination(id: &str, name: &str) -> Option<String> {
    match id {
        "uosc"
            if name.starts_with("scripts/uosc/")
                && (!name.starts_with("scripts/uosc/bin/")
                    || name == crate::platform::UOSC_HELPER) =>
        {
            Some(name.to_owned())
        }
        "uosc" if matches!(name, "fonts/uosc_icons.otf" | "fonts/uosc_textures.ttf") => {
            Some(name.to_owned())
        }
        "subtitle-font" => Some("fonts/LXGWWenKaiScreen.ttf".into()),
        "thumbfast" => Some("scripts/thumbfast.lua".into()),
        _ => None,
    }
}

fn read_entry(
    reader: &mut dyn Read,
    size: u64,
    selected: bool,
    cancel: &AtomicBool,
) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    let mut buffer = [0; 65536];
    let mut count = 0u64;
    loop {
        check_cancel(cancel)?;
        let n = reader
            .read(&mut buffer)
            .map_err(|_| error("archive_corrupt", "归档数据损坏或校验失败。"))?;
        if n == 0 {
            break;
        }
        count += n as u64;
        if count > size || count > MAX_FILE {
            return Err(error("archive_limit", "归档实际展开大小超过声明。"));
        }
        if selected {
            bytes.extend_from_slice(&buffer[..n]);
        }
    }
    if count != size {
        return Err(error("archive_corrupt", "归档内容长度不符。"));
    }
    Ok(bytes)
}

pub fn unpack(asset: &Asset, bytes: &[u8], cancel: &AtomicBool) -> Result<Vec<Payload>> {
    verify(asset, bytes)?; // Authenticate the exact fixed bytes before any parser allocates decoder state.
    check_cancel(cancel)?;
    let mut payloads = Vec::new();
    let mut boundary = Boundary::new();
    match asset.format {
        Format::Raw => payloads.push(Payload {
            path: destination(asset.id, "")
                .ok_or_else(|| error("component_unknown", "未知组件。"))?,
            bytes: bytes.into(),
        }),
        Format::Zip => {
            let mut archive = zip::ZipArchive::new(Cursor::new(bytes))
                .map_err(|_| error("archive_corrupt", "ZIP 归档无效。"))?;
            if archive.len() > MAX_ENTRIES {
                return Err(error("archive_limit", "归档条目过多。"));
            }
            for index in 0..archive.len() {
                let file = archive
                    .by_index(index)
                    .map_err(|_| error("archive_corrupt", "ZIP 条目不可读取。"))?;
                let kind = file.unix_mode().unwrap_or(0) & 0o170000;
                boundary.entry(
                    &file
                        .name()
                        .map_err(|_| error("archive_corrupt", "ZIP 文件名无效。"))?,
                    file.is_dir(),
                    file.size(),
                    !matches!(kind, 0 | 0o100000 | 0o040000) || file.encrypted(),
                )?;
            }
            for index in 0..archive.len() {
                check_cancel(cancel)?;
                let mut file = archive
                    .by_index(index)
                    .map_err(|_| error("archive_corrupt", "ZIP 条目不可读取。"))?;
                if file.is_dir() {
                    continue;
                }
                let path = destination(
                    asset.id,
                    &file
                        .name()
                        .map_err(|_| error("archive_corrupt", "ZIP 文件名无效。"))?,
                );
                let size = file.size();
                let data = read_entry(&mut file, size, path.is_some(), cancel)?;
                if let Some(path) = path {
                    payloads.push(Payload { path, bytes: data });
                }
            }
        }
    }
    check_cancel(cancel)?;
    let required = required_paths(asset.id);
    if required.is_empty() {
        return Err(error("component_unknown", "未知组件。"));
    }
    if required
        .iter()
        .any(|name| !payloads.iter().any(|p| p.path == *name))
    {
        return Err(error("component_incomplete", "固定组件缺少必要文件。"));
    }
    Ok(payloads)
}

pub(crate) fn required_paths(id: &str) -> &'static [&'static str] {
    match id {
        "uosc" => &[
            "scripts/uosc/main.lua",
            #[cfg(target_os = "windows")]
            "scripts/uosc/bin/ziggy-windows.exe",
            #[cfg(target_os = "linux")]
            "scripts/uosc/bin/ziggy-linux",
            "fonts/uosc_icons.otf",
            "fonts/uosc_textures.ttf",
        ],
        "thumbfast" => &["scripts/thumbfast.lua"],
        "subtitle-font" => &["fonts/LXGWWenKaiScreen.ttf"],
        _ => &[],
    }
}

#[cfg(test)]
mod tests;

#[cfg(all(test, target_os = "linux"))]
pub fn prepare_install(
    root: &std::path::Path,
    replace_existing: bool,
    cancel: &AtomicBool,
    progress: &mut impl FnMut(Progress),
) -> Result<deploy::DeploymentPlan> {
    let ids = ASSETS
        .iter()
        .map(|asset| asset.id.to_string())
        .collect::<Vec<_>>();
    prepare_selected(root, &ids, replace_existing, cancel, progress)
}

#[cfg(all(test, target_os = "linux"))]
fn prepare_selected(
    root: &std::path::Path,
    ids: &[String],
    replace_existing: bool,
    cancel: &AtomicBool,
    progress: &mut impl FnMut(Progress),
) -> Result<deploy::DeploymentPlan> {
    if ids.is_empty()
        || ids.len() > ASSETS.len()
        || ids.iter().collect::<BTreeSet<_>>().len() != ids.len()
        || ids
            .iter()
            .any(|id| !ASSETS.iter().any(|asset| asset.id == id))
    {
        return Err(error("component_unknown", "请选择有效的组件。"));
    }
    // Inspect ownership and interrupted operations before fetching anything.
    if crate::deploy::status(root)?.recovery_required {
        return Err(AppError::new(
            "recovery_required",
            "请先恢复未完成操作。",
            "components",
        ));
    }
    let player = crate::config::player_path(root)?;
    let player_hash = deploy::file_hash(&player)?;
    let (payloads, versions) = selected_payloads(ids, cancel, progress)?;
    let mut plan = deploy::prepare_update(root, payloads, replace_existing, versions)?;
    if player_hash.is_some() {
        plan.guard(player, player_hash);
    }
    Ok(plan)
}

pub(crate) fn planned_files(ids: &[String]) -> Result<Vec<deploy::OwnedFile>> {
    static INDEX: std::sync::OnceLock<
        Option<std::collections::BTreeMap<String, Vec<deploy::OwnedFile>>>,
    > = std::sync::OnceLock::new();
    let index = INDEX
        .get_or_init(|| {
            serde_json::from_str(include_str!("../../resources/component-files.json")).ok()
        })
        .as_ref()
        .ok_or_else(|| error("invalid_state", "组件文件清单无效。"))?;
    let mut files = Vec::new();
    for id in ids {
        for file in index
            .get(id)
            .ok_or_else(|| error("component_unknown", "未知组件。"))?
        {
            if let Some(path) = destination(id, &file.path) {
                files.push(deploy::OwnedFile {
                    path,
                    sha256: file.sha256.clone(),
                });
            }
        }
    }
    Ok(files)
}

pub fn selected_payloads(
    ids: &[String],
    cancel: &AtomicBool,
    progress: &mut impl FnMut(Progress),
) -> Result<(Vec<Payload>, std::collections::BTreeMap<String, String>)> {
    let mut payloads = Vec::new();
    let mut versions = std::collections::BTreeMap::new();
    let mut client = None;
    for asset in ASSETS
        .iter()
        .filter(|asset| ids.iter().any(|id| id == asset.id))
    {
        let bytes = acquire(&mut client, asset, cancel, progress)?;
        progress(Progress {
            component: asset.id.into(),
            phase: "verify-extract",
            received: asset.size,
            total: asset.size,
        });
        let files = crate::components::unpack(asset, &bytes, cancel)?;
        let mut actual: Vec<_> = files
            .iter()
            .map(|p| deploy::OwnedFile {
                path: p.path.clone(),
                sha256: deploy::hash_bytes(&p.bytes),
            })
            .collect();
        let mut expected = planned_files(&[asset.id.into()])?;
        actual.sort_by(|a, b| a.path.cmp(&b.path));
        expected.sort_by(|a, b| a.path.cmp(&b.path));
        if actual != expected {
            return Err(error("component_mismatch", "下载内容与安装预览不符。"));
        }
        payloads.extend(files);
        versions.insert(asset.id.into(), asset.version.into());
    }
    payloads.extend(license_materials());
    if cancel.load(std::sync::atomic::Ordering::Relaxed) {
        return Err(AppError::new(
            "cancelled",
            "获取已取消，安装目录未改变。",
            "components",
        ));
    }
    Ok((payloads, versions))
}

fn acquire(
    client: &mut Option<reqwest::blocking::Client>,
    asset: &Asset,
    cancel: &AtomicBool,
    progress: &mut impl FnMut(Progress),
) -> Result<Vec<u8>> {
    #[cfg(debug_assertions)]
    if std::env::var_os("MPVKIT_TEST_MODE").is_some_and(|v| v == "1")
        && let Some(directory) = std::env::var_os("MPVKIT_TEST_ASSETS")
    {
        let name = match asset.id {
            "uosc" => "uosc-5.13.0.zip",
            "thumbfast" => "thumbfast-thumbfast.lua",
            "subtitle-font" => "LXGWWenKaiScreen.ttf",
            _ => return Err(error("component_unknown", "未知组件。")),
        };
        let path = std::path::PathBuf::from(directory).join(name);
        crate::platform::validate_local_path(&path)?;
        let mut file =
            std::fs::File::open(path).map_err(|_| error("asset_missing", "测试固定资产缺失。"))?;
        let bytes = receive(&mut file, asset.size, cancel, |received| {
            progress(Progress {
                component: asset.id.into(),
                phase: "download",
                received,
                total: asset.size,
            })
        })?;
        verify(asset, &bytes)?;
        return Ok(bytes);
    }
    download(client, asset, cancel, progress)
}

pub(crate) fn license_materials() -> Vec<Payload> {
    let files = vec![
        ("LXGWWenKaiScreen-OFL.txt",include_bytes!("../../resources/licenses/LXGWWenKaiScreen-OFL.txt").as_slice()),
        ("uosc-LGPL-2.1.txt",include_bytes!("../../resources/licenses/uosc-LGPL-2.1.txt").as_slice()),
        ("thumbfast-MPL-2.txt",include_bytes!("../../resources/licenses/thumbfast-MPL-2.txt").as_slice()),
        ("material-icons-Apache-2.txt",include_bytes!("../../resources/licenses/material-icons-Apache-2.txt").as_slice()),
        ("uosc-clipboard-BSD-3.txt",include_bytes!("../../resources/licenses/uosc-clipboard-BSD-3.txt").as_slice()),
        ("uosc-browser-BSD-2.txt",include_bytes!("../../resources/licenses/uosc-browser-BSD-2.txt").as_slice()),
        ("uosc-sys-BSD-3.txt",include_bytes!("../../resources/licenses/uosc-sys-BSD-3.txt").as_slice()),
        ("uosc-go-BSD-3.txt",include_bytes!("../../resources/licenses/uosc-go-BSD-3.txt").as_slice()),
        ("uosc-go-PATENTS.txt",include_bytes!("../../resources/licenses/uosc-go-PATENTS.txt").as_slice()),
        ("uosc-go-NOTICES.txt",include_bytes!("../../resources/licenses/uosc-go-NOTICES.txt").as_slice()),
        ("source-materials.json",SOURCE_MATERIALS.as_bytes()),
        ("catalog.json",CATALOG.as_bytes()),
        ("uosc-MpvKit-modifications.txt", "MpvKit integration, 2026-12-07.\nThe fixed uosc 5.13.0 Lua, fonts and helpers are deployed unchanged. MpvKit provides an independent script-opts/uosc.conf layout, scripts/mpvkit.lua menus and input.conf bindings using only public options and messages. No appearance bridge or upstream source patch is deployed.\n".as_bytes()),
        ("THIRD-PARTY.txt", "MpvKit 开发基线第三方材料\n\n这些文本保留固定组件已核对的上游许可与来源，不代表聚合分发材料齐备或发布已验收。\n系统 MPV 由包管理器维护，不随本应用分发。\nuosc 上游附 LGPL2.1 文本，Go 辅助程序内嵌依赖版本及三份模块许可、Go1.23.1许可/PATENTS已保留；Go源码33份独立声明和14个已审阅版权/许可段落已保守保留；完整对应源码及链接适用仍需审阅。\nuosc_icons.otf 与 Google Material Icons Round 固定提交 1c575764826fa5752ddc2bdc6b31ef7cc3233371 原文件逐字节一致，未修改；Apache-2.0 许可原文已保留。Copyright 2019 Google LLC. All Rights Reserved. 纹理字体的完整许可映射仍未完成。\nthumbfast 固定源码及 MPL2 文本未修改。\n完整固定来源见 catalog.json / source-materials.json；releaseReady=false。\n".as_bytes()),
    ];
    files
        .into_iter()
        .map(|(name, bytes)| Payload {
            path: format!("licenses/{name}"),
            bytes: bytes.to_vec(),
        })
        .collect()
}
