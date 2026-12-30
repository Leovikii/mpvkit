use crate::{
    error::{AppError, Result},
    platform,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const OWNER: &str = "MpvKit";
const CONTROL: &str = ".mpvkit";
const MAX_FILES: usize = 2048;
const MAX_FILE: u64 = 512 * 1024 * 1024;
static NEXT_ID: AtomicU64 = AtomicU64::new(0);

fn error(code: &'static str, message: &'static str) -> AppError {
    AppError::new(code, message, "deploy")
}

pub fn operation_id() -> String {
    format!(
        "{:x}-{}-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos(),
        std::process::id(),
        NEXT_ID.fetch_add(1, Ordering::Relaxed)
    )
}

pub fn validate_relative(value: &str) -> Result<()> {
    if value.is_empty()
        || value.len() > 220
        || value.contains(['\\', ':', '<', '>', '"', '|', '?', '*'])
        || value.chars().any(|c| c.is_control())
    {
        return Err(error("unsafe_relative_path", "文件相对路径不安全。"));
    }
    for part in value.split('/') {
        let stem = part
            .split('.')
            .next()
            .unwrap_or_default()
            .to_ascii_uppercase();
        let device = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || ["COM", "LPT"].iter().any(|prefix| {
                stem.strip_prefix(prefix).is_some_and(|s| {
                    ["1", "2", "3", "4", "5", "6", "7", "8", "9", "¹", "²", "³"].contains(&s)
                })
            });
        if part.is_empty() || part == "." || part == ".." || part.ends_with(['.', ' ']) || device {
            return Err(error("unsafe_relative_path", "文件相对路径不安全。"));
        }
    }
    Ok(())
}

fn managed_control_file(relative: &str) -> bool {
    relative == ".mpvkit/settings.json"
}

fn target(root: &Path, relative: &str) -> Result<PathBuf> {
    validate_relative(relative)?;
    if !managed_control_file(relative)
        && relative
            .split('/')
            .next()
            .unwrap()
            .eq_ignore_ascii_case(CONTROL)
    {
        return Err(error("reserved_path", "组件不能写入内部操作记录目录。"));
    }
    let path = root.join(relative);
    platform::validate_local_path(&path)?;
    Ok(path)
}

fn digest_hex(digest: sha2::digest::Output<Sha256>) -> String {
    use std::fmt::Write;
    let mut text = String::with_capacity(64);
    for byte in digest {
        write!(text, "{byte:02x}").expect("writing to a string");
    }
    text
}
pub fn hash_bytes(bytes: &[u8]) -> String {
    digest_hex(Sha256::digest(bytes))
}

pub fn file_hash(path: &Path) -> Result<Option<String>> {
    platform::validate_local_path(path)?;
    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(error("file_unavailable", "文件不可读取或被占用。")),
    };
    let metadata = file
        .metadata()
        .map_err(|_| error("file_unavailable", "文件状态不可读取。"))?;
    if !metadata.is_file() || metadata.len() > MAX_FILE {
        return Err(error(
            "file_limit",
            "目标不是普通文件或超出单文件大小限制。",
        ));
    }
    let mut hash = Sha256::new();
    let mut buffer = [0; 65536];
    let mut count = 0u64;
    loop {
        let size = file
            .read(&mut buffer)
            .map_err(|_| error("file_unavailable", "读取文件失败。"))?;
        if size == 0 {
            break;
        }
        count += size as u64;
        if count > MAX_FILE {
            return Err(error("file_limit", "文件超出大小限制。"));
        }
        hash.update(&buffer[..size]);
    }
    Ok(Some(digest_hex(hash.finalize())))
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OwnedFile {
    pub path: String,
    pub sha256: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct InstallManifest {
    pub schema_version: u32,
    pub owner: String,
    pub installation_id: String,
    pub config_directory: String,
    pub files: Vec<OwnedFile>,
    pub components: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preset_revision: Option<u32>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Journal {
    schema_version: u32,
    owner: String,
    id: String,
    old_manifest: Option<String>,
    new_manifest: Option<String>,
    finished: bool,
    changes: Vec<Change>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Change {
    pub path: String,
    pub before: Option<String>,
    pub after: Option<String>,
    pub backup: Option<String>,
}

#[derive(Clone)]
pub struct Payload {
    pub path: String,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigurationDiff {
    pub path: String,
    pub before: String,
    pub after: String,
}
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeploymentPreview {
    pub id: String,
    pub root: PathBuf,
    pub changes: Vec<Change>,
    pub conflicts: Vec<String>,
    pub configuration_diffs: Vec<ConfigurationDiff>,
    pub no_changes: bool,
}

pub struct DeploymentPlan {
    pub preview: DeploymentPreview,
    created: Instant,
    journal: Journal,
    payloads: Vec<Option<Vec<u8>>>,
    manifest_before: Option<String>,
    guards: Vec<(PathBuf, Option<String>)>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeploymentStatus {
    pub root: PathBuf,
    pub manifest: Option<InstallManifest>,
    pub recovery_required: bool,
}

fn control(root: &Path, name: &str) -> Result<PathBuf> {
    validate_relative(name)?;
    let path = root.join(CONTROL).join(name);
    platform::validate_local_path(&path)?;
    Ok(path)
}

fn read_optional(path: &Path) -> Result<Option<String>> {
    match file_hash(path)? {
        None => Ok(None),
        Some(_) => {
            let file = File::open(path).map_err(|_| error("state_read", "无法读取操作记录。"))?;
            let mut bytes = Vec::new();
            file.take(2 * 1024 * 1024 + 1)
                .read_to_end(&mut bytes)
                .map_err(|_| error("state_read", "无法读取操作记录。"))?;
            if bytes.len() > 2 * 1024 * 1024 {
                return Err(error("state_limit", "操作记录过大，已保留原文件。"));
            }
            String::from_utf8(bytes)
                .map(Some)
                .map_err(|_| error("invalid_state", "操作记录不是 UTF-8，已保留。"))
        }
    }
}

fn decode<T: serde::de::DeserializeOwned>(text: &str) -> Result<T> {
    let value: serde_json::Value = serde_json::from_str(text)
        .map_err(|_| error("invalid_state", "操作记录损坏，已保留原文件。"))?;
    if value["schemaVersion"] != 1 || value["owner"] != OWNER {
        return Err(error(
            "incompatible_state",
            "未知版本或归属的记录，已保留原文件。",
        ));
    }
    serde_json::from_value(value)
        .map_err(|_| error("invalid_state", "操作记录字段不受支持，已保留。"))
}

fn check_owner(root: &Path) -> Result<()> {
    platform::validate_local_path(root)?;
    let directory = root.join(CONTROL);
    platform::validate_local_path(&directory)?;
    if directory.exists() {
        let value = read_optional(&control(root, "owner.json")?)?.ok_or_else(|| {
            error(
                "ownership_unknown",
                "内部目录没有所有权记录，请保留并检查。",
            )
        })?;
        let _: serde_json::Value = decode(&value)?;
    }
    Ok(())
}

fn manifest_text(root: &Path) -> Result<Option<String>> {
    check_owner(root)?;
    let text = read_optional(&control(root, "install.json")?)?;
    if let Some(text) = &text {
        validate_manifest(&decode(text)?)?;
    }
    Ok(text)
}

pub fn default_config_directory() -> String {
    ".".into()
}

impl InstallManifest {
    pub fn newer_preset(&self) -> bool {
        self.preset_revision
            .is_some_and(|r| r > crate::config::PRESET_REVISION)
    }
}
fn validate_manifest(manifest: &InstallManifest) -> Result<()> {
    if manifest.config_directory != default_config_directory() {
        return Err(error("invalid_state", "配置目录布局不受支持。"));
    }
    if manifest.files.len() > MAX_FILES {
        return Err(error("state_limit", "安装记录包含过多文件。"));
    }
    let mut paths = BTreeSet::new();
    for entry in &manifest.files {
        validate_relative(&entry.path)?;
        if (!managed_control_file(&entry.path)
            && entry
                .path
                .split('/')
                .next()
                .unwrap()
                .eq_ignore_ascii_case(CONTROL))
            || !paths.insert(entry.path.to_ascii_lowercase())
            || !valid_hash(&entry.sha256)
        {
            return Err(error("invalid_state", "安装记录包含冲突路径或无效摘要。"));
        }
    }
    Ok(())
}

fn valid_hash(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit())
}

fn validate_backup(path: &str) -> Result<()> {
    validate_relative(path)?;
    let parts: Vec<_> = path.split('/').collect();
    if parts.len() != 3
        || parts[0] != "recovery"
        || !parts[1].bytes().all(|c| c.is_ascii_hexdigit() || c == b'-')
        || parts[1].is_empty()
        || parts[2].parse::<usize>().is_err()
    {
        return Err(error("invalid_state", "备份引用越出已记录操作范围。"));
    }
    Ok(())
}

pub fn status(root: &Path) -> Result<DeploymentStatus> {
    if let Some(text) = read_optional(&control(root, "pending.json")?)? {
        let journal: Journal = decode(&text)?;
        validate_journal(&journal)?;
        if journal.finished {
            let _lock = acquire(root)?;
            if read_optional(&control(root, "pending.json")?)?.as_deref() == Some(&text) {
                clean_transaction(root, &journal)?;
            }
        }
    }
    let manifest = manifest_text(root)?.map(|s| decode(&s)).transpose()?;
    Ok(DeploymentStatus {
        root: root.into(),
        manifest,
        recovery_required: read_optional(&control(root, "pending.json")?)?.is_some(),
    })
}

#[cfg(test)]
pub fn prepare_install(
    root: &Path,
    payloads: Vec<Payload>,
    replace_existing: bool,
    components: BTreeMap<String, String>,
) -> Result<DeploymentPlan> {
    prepare_files(root, payloads, vec![], replace_existing, components, false)
}

// A component update keeps omitted files and their original ownership hashes, even when damaged.
pub fn prepare_update(
    root: &Path,
    payloads: Vec<Payload>,
    replace_existing: bool,
    components: BTreeMap<String, String>,
) -> Result<DeploymentPlan> {
    prepare_files(root, payloads, vec![], replace_existing, components, true)
}

// Fixed component hashes allow a concrete preview without fetching the component bytes.
pub(crate) fn prepare_download(
    root: &Path,
    payloads: Vec<Payload>,
    downloads: Vec<OwnedFile>,
    components: BTreeMap<String, String>,
) -> Result<DeploymentPlan> {
    prepare_files(root, payloads, downloads, true, components, true)
}

fn prepare_files(
    root: &Path,
    payloads: Vec<Payload>,
    downloads: Vec<OwnedFile>,
    replace_existing: bool,
    mut components: BTreeMap<String, String>,
    preserve_omitted: bool,
) -> Result<DeploymentPlan> {
    let old_text = manifest_text(root)?;
    if status(root)?.recovery_required {
        return Err(error("recovery_required", "有未完成操作，请先预览恢复。"));
    }
    if payloads.len() + downloads.len() > MAX_FILES {
        return Err(error("file_limit", "组件文件过多。"));
    }
    let old: Option<InstallManifest> = old_text.as_deref().map(decode).transpose()?;
    if old.as_ref().is_some_and(InstallManifest::newer_preset) {
        return Err(error("newer_preset", "预设版本较新，请先更新 MpvKit。"));
    }
    let owned: BTreeMap<_, _> = old
        .as_ref()
        .map(|m| {
            m.files
                .iter()
                .map(|f| (f.path.to_ascii_lowercase(), f))
                .collect()
        })
        .unwrap_or_default();
    let id = operation_id();
    let mut changes = Vec::new();
    let mut data = Vec::new();
    let mut files = Vec::new();
    let mut conflicts = Vec::new();
    let mut seen = BTreeSet::new();
    let mut total = 0u64;
    let mut guards = Vec::new();
    let entries = payloads
        .into_iter()
        .map(|p| {
            let hash = hash_bytes(&p.bytes);
            (p.path, hash, Some(p.bytes))
        })
        .chain(downloads.into_iter().map(|f| (f.path, f.sha256, None)));
    for (relative, after, bytes) in entries {
        let path = target(root, &relative)?;
        if !valid_hash(&after) {
            return Err(error("invalid_state", "组件文件摘要无效。"));
        }
        let key = relative.to_ascii_lowercase();
        if !seen.insert(key.clone()) {
            return Err(error("duplicate_path", "组件文件路径重复。"));
        }
        let size = bytes.as_ref().map_or(0, |b| b.len() as u64);
        total += size;
        if size > MAX_FILE || total > 1024 * 1024 * 1024 {
            return Err(error("file_limit", "组件展开大小超过限制。"));
        }
        let before = file_hash(&path)?;
        let previous = owned.get(&key).copied();
        if previous.is_some_and(|entry| {
            before.is_some()
                && before.as_deref() != Some(&entry.sha256)
                && !(crate::config::editable(&relative)
                    && (before.as_deref() == Some(&after) || replace_existing))
        }) || (previous.is_none() && before.is_some() && !replace_existing)
        {
            conflicts.push(relative.clone());
        }
        let backup = before
            .as_ref()
            .map(|_| format!("recovery/{id}/{}", changes.len()));
        files.push(OwnedFile {
            path: relative.clone(),
            sha256: after.clone(),
        });
        if before.as_deref() != Some(&after) || previous.is_none() {
            changes.push(Change {
                path: relative,
                before,
                after: Some(after),
                backup,
            });
            data.push(bytes);
        } else {
            guards.push((path, before));
        }
    }
    // Omitted owned files are removed only when their recorded bytes still match.
    // User modifications are left in place and lose ownership when uninstalling.
    for previous in owned
        .values()
        .filter(|f| !seen.contains(&f.path.to_ascii_lowercase()))
    {
        let before = file_hash(&target(root, &previous.path)?)?;
        if preserve_omitted {
            files.push((*previous).clone());
            guards.push((root.join(&previous.path), before));
            continue;
        }
        if before.is_none() || before.as_deref() != Some(&previous.sha256) {
            continue;
        }
        changes.push(Change {
            path: previous.path.clone(),
            backup: Some(format!("recovery/{id}/{}", changes.len())),
            before,
            after: None,
        });
        data.push(None);
    }
    files.sort_by(|a, b| a.path.cmp(&b.path));
    if preserve_omitted && let Some(old) = &old {
        let mut retained = old.components.clone();
        retained.append(&mut components);
        components = retained;
    }
    let manifest = InstallManifest {
        schema_version: 1,
        owner: OWNER.into(),
        installation_id: id.clone(),
        files,
        config_directory: default_config_directory(),
        components,
        preset_revision: old.as_ref().and_then(|m| m.preset_revision),
    };
    conflicts.extend(script_conflicts(root, &manifest)?);
    let no_changes = changes.is_empty()
        && old
            .as_ref()
            .is_some_and(|m| m.files == manifest.files && m.components == manifest.components);
    let new_text = serde_json::to_string_pretty(&manifest)
        .map_err(|_| error("state_write", "无法生成安装记录。"))?;
    let mut plan = make_plan(
        root,
        Journal {
            schema_version: 1,
            owner: OWNER.into(),
            id,
            changes,
            old_manifest: old_text,
            new_manifest: Some(new_text),
            finished: false,
        },
        conflicts,
        data,
        no_changes,
    )?;
    plan.guards.extend(guards);
    Ok(plan)
}

pub(crate) fn read_bytes(path: &Path) -> Result<Vec<u8>> {
    platform::validate_local_path(path)?;
    let file = File::open(path).map_err(|_| error("file_unavailable", "文件无法读取。"))?;
    if !file
        .metadata()
        .map_err(|_| error("file_unavailable", "文件状态不可读取。"))?
        .is_file()
    {
        return Err(error("file_limit", "目标不是普通文件。"));
    }
    let mut bytes = Vec::new();
    file.take(MAX_FILE + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| error("file_unavailable", "文件读取失败。"))?;
    if bytes.len() as u64 > MAX_FILE {
        return Err(error("file_limit", "文件超出大小限制。"));
    }
    Ok(bytes)
}

fn read_backup(root: &Path, relative: &str) -> Result<Vec<u8>> {
    validate_backup(relative)?;
    let path = control(root, relative)?;
    let hash = file_hash(&path)?;
    if hash.is_none() {
        return Err(error(
            "backup_missing",
            "恢复所需备份缺失，已保留当前文件。",
        ));
    }
    read_bytes(&path)
}

fn make_plan(
    root: &Path,
    journal: Journal,
    conflicts: Vec<String>,
    payloads: Vec<Option<Vec<u8>>>,
    no_changes: bool,
) -> Result<DeploymentPlan> {
    let mut configuration_diffs = Vec::new();
    for (change, bytes) in journal.changes.iter().zip(&payloads) {
        if crate::config::editable(&change.path) {
            let before = if change.before.is_some() {
                String::from_utf8_lossy(&read_bytes(&root.join(&change.path))?).into_owned()
            } else {
                String::new()
            };
            let after = bytes
                .as_ref()
                .map(|b| String::from_utf8_lossy(b).into_owned())
                .unwrap_or_default();
            if before.len() <= 1024 * 1024 && after.len() <= 1024 * 1024 {
                configuration_diffs.push(ConfigurationDiff {
                    path: change.path.clone(),
                    before,
                    after,
                });
            }
        }
    }
    Ok(DeploymentPlan {
        manifest_before: journal
            .old_manifest
            .as_ref()
            .map(|s| hash_bytes(s.as_bytes())),
        preview: DeploymentPreview {
            id: journal.id.clone(),
            root: root.into(),
            changes: journal.changes.clone(),
            conflicts,
            configuration_diffs,
            no_changes,
        },
        created: Instant::now(),
        journal,
        payloads,
        guards: Vec::new(),
    })
}

#[cfg(test)]
pub fn prepare_uninstall(root: &Path) -> Result<DeploymentPlan> {
    let mut plan = prepare_install(root, vec![], false, BTreeMap::new())?;
    plan.journal.new_manifest = None;
    plan.preview.no_changes = plan.journal.old_manifest.is_none();
    Ok(plan)
}

pub(crate) fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    platform::validate_local_path(path)?;
    let parent = path
        .parent()
        .ok_or_else(|| error("unsafe_path", "文件没有父目录。"))?;
    fs::create_dir_all(parent).map_err(|_| error("write_failed", "无法创建目标目录。"))?;
    platform::validate_local_path(path)?;
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(path)
        .map_err(|_| error("write_failed", "无法新建文件，可能已存在或被占用。"))?;
    #[cfg(test)]
    let ready = tests::inject_write_failure(path, &mut file, bytes);
    #[cfg(not(test))]
    let ready: std::io::Result<()> = Ok(());
    let written = ready
        .and_then(|_| file.write_all(bytes))
        .and_then(|_| file.sync_all());
    if written.is_err() {
        // Only this create_new call owns the incomplete file; an open failure must not delete it.
        drop(file);
        let _ = fs::remove_file(path);
    }
    written.map_err(|_| error("write_failed", "文件写入失败，请检查空间和权限。"))
}

pub(crate) fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    platform::validate_local_path(path)?;
    let temporary = path.with_file_name(format!(".mpvkit-{}.tmp", operation_id()));
    write_new(&temporary, bytes)?;
    let result = platform::replace_file(&temporary, path);
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

fn set_content(path: &Path, bytes: Option<&[u8]>) -> Result<()> {
    platform::validate_local_path(path)?;
    match bytes {
        Some(bytes) => atomic_write(path, bytes),
        None => match fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(_) => Err(error("remove_failed", "文件无法移除，可能被占用。")),
        },
    }
}

#[derive(Debug)]
pub(crate) struct TargetLock(File);
impl Drop for TargetLock {
    fn drop(&mut self) {
        // Unlock explicitly: a concurrent Unix spawn may briefly inherit the open description.
        let _ = self.0.unlock();
    }
}

pub(crate) fn acquire(root: &Path) -> Result<TargetLock> {
    let lock = lock_target(root)?;
    check_owner(root)?;
    fs::create_dir_all(root).map_err(|_| error("write_failed", "无法创建安装目标。"))?;
    let directory = root.join(CONTROL);
    match fs::create_dir(&directory) {
        Ok(()) => {
            if let Err(failure) = write_new(
                &control(root, "owner.json")?,
                br#"{"schemaVersion":1,"owner":"MpvKit"}"#,
            ) {
                // This call created it; remove only while empty, never a pre-existing directory.
                let _ = fs::remove_dir(&directory);
                return Err(failure);
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => check_owner(root)?,
        Err(_) => return Err(error("write_failed", "无法创建操作目录。")),
    }
    Ok(lock)
}

// The lock survives complete removal of the target and is shared with playback helpers.
pub(crate) fn lock_target(root: &Path) -> Result<TargetLock> {
    platform::validate_local_path(root)?;
    let parent = root
        .parent()
        .ok_or_else(|| error("unsafe_target_root", "目标目录无效。"))?;
    fs::create_dir_all(parent).map_err(|_| error("write_failed", "无法创建操作锁目录。"))?;
    let key = root.to_string_lossy();
    #[cfg(target_os = "windows")]
    let key = key.to_lowercase();
    let lock_path = parent.join(format!(".mpvkit-{}.lock", hash_bytes(key.as_bytes())));
    platform::validate_local_path(&lock_path)?;
    let mut options = OpenOptions::new();
    options.read(true).write(true).create(true).truncate(false);
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600).custom_flags(libc::O_NOFOLLOW);
    }
    let file = options
        .open(lock_path)
        .map_err(|_| error("target_lock_io", "无法打开安装目标的操作锁。"))?;
    file.try_lock()
        .map_err(|_| error("target_locked", "另一个进程正在操作此安装目标。"))?;
    Ok(TargetLock(file))
}

fn validate_plan(plan: &DeploymentPlan) -> Result<()> {
    for (path, hash) in &plan.guards {
        if file_hash(path)? != *hash {
            return Err(error("stale_preview", "配置在预览后改变，请重新预览。"));
        }
    }
    if let Some(text) = &plan.journal.new_manifest {
        let manifest: InstallManifest = decode(text)?;
        if !script_conflicts(&plan.preview.root, &manifest)?.is_empty() {
            return Err(error(
                "script_conflict",
                "自动脚本目录出现未管理内容，请保留并使用独立目录，或先手动移出冲突脚本。",
            ));
        }
    }
    if plan.created.elapsed() > Duration::from_secs(300) {
        return Err(error("stale_preview", "部署预览已过期，请重新预览。"));
    }
    if !plan.preview.conflicts.is_empty() {
        return Err(error(
            "file_conflict",
            "发现用户文件或修改，请保留并处理冲突。",
        ));
    }
    if file_hash(&control(&plan.preview.root, "install.json")?)? != plan.manifest_before {
        return Err(error("stale_preview", "安装记录已变化，请重新预览。"));
    }
    for change in &plan.journal.changes {
        if file_hash(&target(&plan.preview.root, &change.path)?)? != change.before {
            return Err(error("stale_preview", "预览后目标文件已变化，请重新预览。"));
        }
    }
    Ok(())
}

fn begin(plan: &DeploymentPlan) -> Result<()> {
    let root = &plan.preview.root;
    let bytes = serde_json::to_vec_pretty(&plan.journal)
        .map_err(|_| error("state_write", "无法生成恢复记录。"))?;
    // The durable journal precedes staging, backups, and all target mutations.
    atomic_write(&control(root, "pending.json")?, &bytes)?;
    for (index, change) in plan.journal.changes.iter().enumerate() {
        if let Some(relative) = &change.backup {
            let source = target(root, &change.path)?;
            let backup = control(root, relative)?;
            let data = read_bytes(&source)?;
            if Some(hash_bytes(&data)) != change.before {
                return Err(error("stale_preview", "备份前文件已变化。"));
            }
            write_new(&backup, &data)?;
        }
        if let Some(bytes) = &plan.payloads[index] {
            let staged = control(root, &format!("staging/{}/{index}", plan.journal.id))?;
            write_new(&staged, bytes)?;
            if file_hash(&staged)? != change.after {
                return Err(error("stage_failed", "暂存文件校验失败。"));
            }
        }
    }
    Ok(())
}

fn apply_change(root: &Path, journal: &Journal, index: usize) -> Result<()> {
    let change = &journal.changes[index];
    if file_hash(&target(root, &change.path)?)? != change.before {
        return Err(error("stale_preview", "执行前文件状态已变化，已停止覆盖。"));
    }
    let bytes = change
        .after
        .as_ref()
        .map(|_| {
            let path = control(root, &format!("staging/{}/{index}", journal.id))?;
            let bytes = read_bytes(&path)?;
            if Some(hash_bytes(&bytes)) != change.after {
                return Err(error("stage_failed", "暂存文件已变化。"));
            }
            Ok(bytes)
        })
        .transpose()?;
    set_content(&target(root, &change.path)?, bytes.as_deref())?;
    if file_hash(&target(root, &change.path)?)? != change.after {
        return Err(error("verify_failed", "部署后文件校验失败。"));
    }
    Ok(())
}

impl DeploymentPlan {
    pub(crate) fn supply_downloads(&mut self, payloads: Vec<Payload>) -> Result<()> {
        let manifest: InstallManifest = decode(
            self.journal
                .new_manifest
                .as_deref()
                .ok_or_else(|| error("invalid_state", "缺少目标安装记录。"))?,
        )?;
        let mut seen = BTreeSet::new();
        for payload in payloads {
            let hash = hash_bytes(&payload.bytes);
            if !seen.insert(payload.path.clone())
                || !manifest
                    .files
                    .iter()
                    .any(|f| f.path == payload.path && f.sha256 == hash)
            {
                return Err(error("component_mismatch", "下载内容与安装预览不符。"));
            }
            if let Some(index) = self
                .journal
                .changes
                .iter()
                .position(|c| c.path == payload.path)
            {
                self.payloads[index] = Some(payload.bytes);
            }
        }
        self.require_payloads()
    }
    fn require_payloads(&self) -> Result<()> {
        if self
            .journal
            .changes
            .iter()
            .zip(&self.payloads)
            .any(|(c, p)| c.after.is_some() && p.is_none())
        {
            return Err(error("component_incomplete", "安装内容尚未下载完整。"));
        }
        Ok(())
    }
    pub(crate) fn mark_preset(&mut self) -> Result<()> {
        let mut manifest: InstallManifest = decode(
            self.journal
                .new_manifest
                .as_deref()
                .ok_or_else(|| error("invalid_state", "缺少目标安装记录。"))?,
        )?;
        if manifest.preset_revision != Some(crate::config::PRESET_REVISION) {
            manifest.preset_revision = Some(crate::config::PRESET_REVISION);
            self.journal.new_manifest = Some(
                serde_json::to_string_pretty(&manifest)
                    .map_err(|_| error("state_write", "无法生成安装记录。"))?,
            );
            self.preview.no_changes = false;
        }
        Ok(())
    }
    pub(crate) fn validate(&self) -> Result<()> {
        validate_plan(self)
    }

    pub(crate) fn guard(&mut self, path: PathBuf, hash: Option<String>) {
        if !self
            .guards
            .iter()
            .any(|(existing, expected)| existing == &path && expected == &hash)
        {
            self.guards.push((path, hash));
        }
    }
}

pub fn execute(plan: DeploymentPlan) -> Result<DeploymentStatus> {
    plan.require_payloads()?;
    if plan.created.elapsed() > Duration::from_secs(300) {
        return Err(error("stale_preview", "部署预览已过期，请重新预览。"));
    }
    if !plan.preview.conflicts.is_empty() {
        return Err(error(
            "file_conflict",
            "发现用户文件或修改，请保留并处理冲突。",
        ));
    }
    let root = &plan.preview.root;
    let _lock = acquire(root)?;
    if status(root)?.recovery_required {
        return Err(error("recovery_required", "请先恢复未完成操作。"));
    }
    validate_plan(&plan)?;
    if plan.preview.no_changes {
        return status(root);
    }
    let applied = (|| {
        begin(&plan)?;
        for index in 0..plan.journal.changes.len() {
            apply_change(root, &plan.journal, index)?;
        }
        set_content(
            &control(root, "install.json")?,
            plan.journal.new_manifest.as_deref().map(str::as_bytes),
        )?;
        Ok(())
    })();
    match applied {
        Ok(()) => {
            complete_transaction(root, &plan.journal)?;
            status(root)
        }
        Err(original) => {
            if read_optional(&control(root, "pending.json")?)?.is_some()
                && rollback(root, &plan.journal).is_err()
            {
                return Err(error(
                    "recovery_required",
                    "操作失败且未能完整恢复，备份与记录已保留。",
                ));
            }
            Err(original)
        }
    }
}

fn validate_journal(journal: &Journal) -> Result<()> {
    if journal.schema_version != 1
        || journal.owner != OWNER
        || journal.changes.len() > MAX_FILES
        || journal.id.is_empty()
        || !journal
            .id
            .bytes()
            .all(|b| b.is_ascii_hexdigit() || b == b'-')
    {
        return Err(error("invalid_state", "恢复记录的操作范围无效。"));
    }
    let mut paths = BTreeSet::new();
    for (index, change) in journal.changes.iter().enumerate() {
        validate_relative(&change.path)?;
        if !paths.insert(change.path.to_ascii_lowercase())
            || change.before.as_ref().is_some_and(|h| !valid_hash(h))
            || change.after.as_ref().is_some_and(|h| !valid_hash(h))
            || change.backup
                != change
                    .before
                    .as_ref()
                    .map(|_| format!("recovery/{}/{index}", journal.id))
        {
            return Err(error("invalid_state", "恢复记录的路径或摘要无效。"));
        }
    }
    for text in [&journal.old_manifest, &journal.new_manifest]
        .into_iter()
        .flatten()
    {
        validate_manifest(&decode(text)?)?;
    }
    Ok(())
}

fn recovery_conflicts(root: &Path, journal: &Journal) -> Result<Vec<String>> {
    validate_journal(journal)?;
    let mut conflicts = vec![];
    for change in &journal.changes {
        let current = file_hash(&target(root, &change.path)?)?;
        if current != change.before && current != change.after {
            conflicts.push(change.path.clone());
        }
        if current != change.before
            && let Some(relative) = &change.backup
            && Some(hash_bytes(&read_backup(root, relative)?)) != change.before
        {
            return Err(error("backup_changed", "备份摘要不匹配，已停止恢复。"));
        }
    }
    let current = read_optional(&control(root, "install.json")?)?;
    if current != journal.old_manifest && current != journal.new_manifest {
        conflicts.push(".mpvkit/install.json".into());
    }
    Ok(conflicts)
}

fn rollback(root: &Path, journal: &Journal) -> Result<()> {
    if !recovery_conflicts(root, journal)?.is_empty() {
        return Err(error(
            "recovery_conflict",
            "恢复目标有新的用户修改，未覆盖。",
        ));
    }
    for change in journal.changes.iter().rev() {
        let path = target(root, &change.path)?;
        if file_hash(&path)? == change.before {
            continue;
        }
        let bytes = change
            .backup
            .as_ref()
            .map(|b| read_backup(root, b))
            .transpose()?;
        // Recheck immediately before each restore; rollback is itself restartable.
        if file_hash(&path)? != change.after {
            return Err(error("recovery_conflict", "恢复时文件状态发生变化。"));
        }
        set_content(&path, bytes.as_deref())?;
    }
    set_content(
        &control(root, "install.json")?,
        journal.old_manifest.as_deref().map(str::as_bytes),
    )?;
    complete_transaction(root, journal)?;
    Ok(())
}

fn complete_transaction(root: &Path, journal: &Journal) -> Result<()> {
    let mut finished = journal.clone();
    finished.finished = true;
    let bytes = serde_json::to_vec_pretty(&finished)
        .map_err(|_| error("state_write", "无法记录操作完成状态。"))?;
    atomic_write(&control(root, "pending.json")?, &bytes)?;
    clean_transaction(root, &finished)
}

fn prune_empty(root: &Path, path: &Path) {
    let mut directory = path.parent();
    while let Some(parent) = directory.filter(|p| *p != root && p.starts_with(root)) {
        if platform::validate_local_path(parent).is_err() || fs::remove_dir(parent).is_err() {
            break;
        }
        directory = parent.parent();
    }
}

fn clean_transaction(root: &Path, journal: &Journal) -> Result<()> {
    validate_journal(journal)?;
    for (index, change) in journal.changes.iter().enumerate() {
        for (name, expected) in [
            (format!("recovery/{}/{index}", journal.id), &change.before),
            (format!("staging/{}/{index}", journal.id), &change.after),
        ] {
            let path = control(root, &name)?;
            if let Some(current) = file_hash(&path)? {
                if Some(&current) != expected.as_ref() {
                    return Err(error(
                        "cleanup_changed",
                        "事务临时文件被修改，已保留；请检查后重试。",
                    ));
                }
                fs::remove_file(&path)
                    .map_err(|_| error("cleanup_failed", "临时文件被占用，下次检查将重试清理。"))?;
            }
            prune_empty(root, &path);
        }
        if file_hash(&target(root, &change.path)?)?.is_none() {
            prune_empty(root, &target(root, &change.path)?);
        }
    }
    fs::remove_file(control(root, "pending.json")?)
        .map_err(|_| error("cleanup_failed", "操作完成记录无法清理，下次检查将重试。"))?;
    Ok(())
}

pub struct RecoveryPlan {
    pub preview: DeploymentPreview,
    journal: Journal,
    journal_hash: String,
    current: Vec<Option<String>>,
    manifest_hash: Option<String>,
    created: Instant,
}

pub fn prepare_recovery(root: &Path) -> Result<RecoveryPlan> {
    check_owner(root)?;
    let text = read_optional(&control(root, "pending.json")?)?
        .ok_or_else(|| error("nothing_to_recover", "没有待恢复操作。"))?;
    let journal: Journal = decode(&text)?;
    if journal.finished {
        return Err(error(
            "cleanup_failed",
            "操作已完成，请刷新以重试临时文件清理。",
        ));
    }
    let conflicts = recovery_conflicts(root, &journal)?;
    let current = journal
        .changes
        .iter()
        .map(|c| file_hash(&target(root, &c.path)?))
        .collect::<Result<_>>()?;
    Ok(RecoveryPlan {
        preview: DeploymentPreview {
            configuration_diffs: Vec::new(),
            id: operation_id(),
            root: root.into(),
            changes: journal
                .changes
                .iter()
                .map(|c| Change {
                    path: c.path.clone(),
                    before: c.after.clone(),
                    after: c.before.clone(),
                    backup: c.backup.clone(),
                })
                .collect(),
            conflicts,
            no_changes: false,
        },
        journal,
        journal_hash: hash_bytes(text.as_bytes()),
        current,
        manifest_hash: file_hash(&control(root, "install.json")?)?,
        created: Instant::now(),
    })
}

pub fn recover(plan: RecoveryPlan) -> Result<DeploymentStatus> {
    let root = &plan.preview.root;
    let _lock = acquire(root)?;
    if plan.created.elapsed() > Duration::from_secs(300)
        || file_hash(&control(root, "pending.json")?)? != Some(plan.journal_hash)
        || file_hash(&control(root, "install.json")?)? != plan.manifest_hash
    {
        return Err(error("stale_preview", "恢复预览已变化或过期。"));
    }
    for (change, expected) in plan.journal.changes.iter().zip(plan.current) {
        if file_hash(&target(root, &change.path)?)? != expected {
            return Err(error("stale_preview", "恢复预览后文件已变化。"));
        }
    }
    rollback(root, &plan.journal)?;
    status(root)
}

#[cfg(test)]
mod tests;

pub(crate) fn script_conflicts(root: &Path, manifest: &InstallManifest) -> Result<Vec<String>> {
    if !manifest.components.contains_key("uosc") {
        return Ok(vec![]);
    }
    let prefix = "scripts/";
    let directory = root.join(&manifest.config_directory).join("scripts");
    platform::validate_local_path(&directory)?;
    let entries = match fs::read_dir(&directory) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(vec![]),
        Err(_) => return Err(error("script_conflict", "自动脚本目录不可读取。")),
    };
    let allowed: BTreeSet<String> = manifest
        .files
        .iter()
        .filter_map(|f| f.path.strip_prefix(prefix))
        .filter_map(|p| p.split('/').next())
        .map(str::to_ascii_lowercase)
        .collect();
    let mut conflicts = Vec::new();
    for (index, entry) in entries.enumerate() {
        if index >= MAX_FILES {
            return Err(error(
                "file_limit",
                "自动脚本目录条目过多，请使用独立目标。",
            ));
        }
        let entry = entry.map_err(|_| error("script_conflict", "自动脚本目录项无法读取。"))?;
        platform::validate_local_path(&entry.path())?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if !allowed.contains(&name.to_ascii_lowercase()) {
            conflicts.push(format!("{prefix}{name}"));
        } else if entry
            .file_type()
            .map_err(|_| error("script_conflict", "脚本类型无法读取。"))?
            .is_dir()
        {
            for main in ["main.lua", "main.js"] {
                let relative = format!("{prefix}{name}/{main}");
                if entry.path().join(main).exists()
                    && !manifest
                        .files
                        .iter()
                        .any(|f| f.path.eq_ignore_ascii_case(&relative))
                {
                    conflicts.push(relative);
                }
            }
        }
    }
    Ok(conflicts)
}
