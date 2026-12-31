use crate::{
    config, deploy,
    error::{AppError, Result},
    mpv,
};
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComponentHealth {
    pub id: String,
    pub version: Option<String>,
    pub ready: bool,
    pub issues: Vec<String>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub root: PathBuf,
    pub player_directory: PathBuf,
    pub config_directory: PathBuf,
    pub config_directory_source: &'static str,
    pub root_exists: bool,
    pub config_directory_exists: bool,
    pub generation: Option<String>,
    pub components: Vec<ComponentHealth>,
    pub player_ready: bool,
    pub player_installed: bool,
    pub components_ready: bool,
    pub settings_ready: bool,
    pub configuration_installed: bool,
    pub preset_status: Option<&'static str>,
    pub configuration_modified: bool,
    pub config_modified_at: Option<u64>,
    pub recovery_required: bool,
    pub issues: Vec<String>,
}
pub fn status(root: &Path) -> Result<Report> {
    inspect(Some(root), deploy::file_hash)
}
pub fn display_status() -> Result<Report> {
    inspect(None, display_hash)
}

fn display_hash(path: &Path) -> Result<Option<String>> {
    if !path.ends_with("fonts/LXGWWenKaiScreen.ttf") {
        return deploy::file_hash(path);
    }
    crate::platform::validate_local_path(path)?;
    let Ok(metadata) = path.metadata() else {
        return deploy::file_hash(path);
    };
    let Ok(modified) = metadata.modified() else {
        return deploy::file_hash(path);
    };
    struct FontHash {
        path: PathBuf,
        len: u64,
        modified: std::time::SystemTime,
        hash: String,
    }
    static FONT: std::sync::Mutex<Option<FontHash>> = std::sync::Mutex::new(None);
    if let Ok(cache) = FONT.lock()
        && let Some(entry) = cache.as_ref()
        && entry.path == path
        && entry.len == metadata.len()
        && entry.modified == modified
    {
        return Ok(Some(entry.hash.clone()));
    }
    let hash = deploy::file_hash(path)?;
    if let Some(hash) = &hash
        && let Ok(mut cache) = FONT.lock()
    {
        *cache = Some(FontHash {
            path: path.into(),
            len: metadata.len(),
            modified,
            hash: hash.clone(),
        });
    }
    Ok(hash)
}
fn inspect(root: Option<&Path>, hash_file: fn(&Path) -> Result<Option<String>>) -> Result<Report> {
    let player_path = config::player_path(root.unwrap_or(Path::new("")))?;
    #[cfg(target_os = "windows")]
    let location = crate::platform::windows_mpv::config_location(&player_path)?;
    #[cfg(target_os = "linux")]
    let location = crate::platform::mpv_config_location()?;
    let root = root.unwrap_or(&location.directory);
    let deployment = deploy::status(root)?;
    let config_directory = config::directory(root)?;
    crate::platform::validate_local_path(&config_directory)?;
    let mut report = Report {
        root: root.into(),
        player_directory: player_path.parent().unwrap().into(),
        root_exists: root.is_dir(),
        config_directory_exists: config_directory.is_dir(),
        config_directory,
        config_directory_source: location.source,
        generation: None,
        components: vec![],
        player_ready: false,
        player_installed: player_path.is_file(),
        components_ready: false,
        settings_ready: false,
        configuration_installed: false,
        preset_status: None,
        configuration_modified: false,
        config_modified_at: None,
        recovery_required: deployment.recovery_required,
        issues: vec![],
    };
    {
        let player = mpv::inspect_managed(&player_path, true).ok();
        report.components.push(ComponentHealth {
            id: "mpv".into(),
            ready: player.is_some(),
            version: player.map(|p| p.version),
            issues: vec![],
        });
        report.player_ready = report.components[0].ready;
    }
    if let Some(m) = deployment.manifest {
        report.generation = Some(m.installation_id.clone());
        for file in &m.files {
            deploy::validate_relative(&file.path)?;
            let hash = hash_file(&root.join(&file.path))?;
            if (!config::editable(&file.path) || hash.is_none())
                && hash.as_deref() != Some(&file.sha256)
            {
                report.issues.push(file.path.clone());
            }
        }
        report.player_ready = report.components[0].ready;
        for id in ["uosc", "thumbfast", "subtitle-font"] {
            let issues: Vec<_> = report
                .issues
                .iter()
                .filter(|p| match id {
                    "uosc" => p.contains("uosc"),
                    "thumbfast" => p.as_str() == "scripts/thumbfast.lua",
                    _ => p.ends_with("fonts/LXGWWenKaiScreen.ttf"),
                })
                .cloned()
                .collect();
            let ready = issues.is_empty()
                && crate::components::required_paths(id)
                    .iter()
                    .all(|required| {
                        m.files.iter().any(|f| f.path == *required) && root.join(required).is_file()
                    });
            report.components.push(ComponentHealth {
                id: id.into(),
                version: m.components.get(id).cloned(),
                ready,
                issues,
            });
        }
        report.components_ready = report.components.iter().all(|c| c.ready);
        report.configuration_installed = m.files.iter().any(|f| f.path == "mpv.conf");
        if m.newer_preset() {
            report.preset_status = Some("newer");
        } else if report.configuration_installed {
            report.preset_status = match m.preset_revision {
                None => Some("outdated"),
                Some(revision) if revision < config::PRESET_REVISION => Some("outdated"),
                _ => None,
            };
        }
        report.settings_ready = config::portable::ready(root)?;
        report.configuration_modified = config::modified(root)?;
        // Actual main-file mtime; never substitutes a cached save/inspection time.
        report.config_modified_at = config::portable::modified_at(&root.join("mpv.conf"));
    }
    Ok(report)
}
pub fn require_components(root: &Path) -> Result<()> {
    let report = status(root)?;
    if report.recovery_required || !report.components_ready {
        return Err(AppError::new(
            "components_required",
            "请先安装或修复播放器。",
            "setup",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn cached_font_is_for_display_only() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("fonts/LXGWWenKaiScreen.ttf");
        std::fs::create_dir(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"font").unwrap();
        assert_eq!(
            display_hash(&path).unwrap(),
            deploy::file_hash(&path).unwrap()
        );
        std::fs::write(&path, b"new font").unwrap();
        assert_eq!(
            display_hash(&path).unwrap(),
            deploy::file_hash(&path).unwrap()
        );
    }
    use super::*;
    #[cfg(target_os = "linux")]
    #[test]
    fn system_mpv_is_visible_without_mpvkit_installation() {
        let root =
            std::env::temp_dir().join(format!("mpvkit-system-status-{}", deploy::operation_id()));
        let path = config::player_path(&root).unwrap();
        let expected = mpv::inspect(&path)
            .ok()
            .filter(|_| mpv::ensure_managed_options(&path).is_ok());
        let report = status(&root).unwrap();
        let player = report.components.iter().find(|c| c.id == "mpv").unwrap();
        assert_eq!(player.ready, expected.is_some());
        assert_eq!(player.version, expected.map(|p| p.version));
        assert_eq!(report.player_ready, player.ready);
        assert!(!report.components_ready && !report.settings_ready);
        assert!(report.generation.is_none());
        assert!(!root.exists());
    }
    #[test]
    fn core_and_configuration_have_independent_health_and_real_mtime() {
        let root = std::env::temp_dir().join(format!("mpvkit-health-{}", deploy::operation_id()));
        let path = config::player_path(&root).unwrap();
        assert_eq!(
            status(&root).unwrap().player_ready,
            mpv::inspect(&path).is_ok() && mpv::ensure_managed_options(&path).is_ok()
        );
        assert!(!root.exists());
        #[cfg(target_os = "windows")]
        mpv::fixture_player(&root);
        let mut files = Vec::new();
        for name in crate::components::ASSETS
            .iter()
            .flat_map(|a| crate::components::required_paths(a.id))
        {
            files.push(deploy::Payload {
                path: (*name).into(),
                bytes: b"fixture".to_vec(),
            });
        }
        deploy::execute(
            deploy::prepare_install(
                &root,
                files,
                false,
                std::collections::BTreeMap::from([("mpv".into(), "fixture".into())]),
            )
            .unwrap(),
        )
        .unwrap();
        let core = status(&root).unwrap();
        assert_eq!(
            core.player_ready,
            config::player_path(&root).unwrap().is_file()
        );
        assert!(!core.settings_ready);
        assert!(!root.join("mpv.conf").exists());
        deploy::execute(config::prepare_portable(&root, Default::default(), false).unwrap())
            .unwrap();
        let configured = status(&root).unwrap();
        assert!(configured.settings_ready);
        assert!(configured.config_modified_at.is_some());
        let manifest_path = root.join(".mpvkit/install.json");
        let mut manifest = deploy::status(&root).unwrap().manifest.unwrap();
        for (revision, expected) in [
            (None, Some("outdated")),
            (Some(5), Some("outdated")),
            (Some(0), Some("outdated")),
            (Some(config::PRESET_REVISION + 1), Some("newer")),
            (Some(config::PRESET_REVISION), None),
        ] {
            manifest.preset_revision = revision;
            let bytes = serde_json::to_vec_pretty(&manifest).unwrap();
            std::fs::write(&manifest_path, &bytes).unwrap();
            assert_eq!(status(&root).unwrap().preset_status, expected);
            assert_eq!(
                std::fs::read(&manifest_path).unwrap(),
                bytes,
                "detection must not write a revision"
            );
        }
        let path = root.join("mpv.conf");
        let mut bytes = std::fs::read(&path).unwrap();
        bytes.extend(
            b"
volume=20
",
        );
        std::fs::write(&path, bytes).unwrap();
        let changed = status(&root).unwrap();
        assert!(changed.settings_ready && changed.configuration_modified);
        assert_eq!(
            changed.config_modified_at,
            Some(
                std::fs::metadata(&path)
                    .unwrap()
                    .modified()
                    .unwrap()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_millis() as u64
            )
        );
        std::fs::remove_file(&path).unwrap();
        assert!(!status(&root).unwrap().settings_ready);
        assert_eq!(status(&root).unwrap().config_modified_at, None);
        deploy::execute(config::prepare_portable(&root, Default::default(), false).unwrap())
            .unwrap();
        #[cfg(target_os = "windows")]
        {
            std::fs::remove_file(root.join("mpv.exe")).unwrap();
            assert!(config::prepare_portable(&root, Default::default(), false).is_err());
        }
        std::fs::remove_dir_all(root).unwrap();
    }
}

pub fn preview_draft(
    root: &Path,
    settings: config::Settings,
    replace: bool,
) -> Result<(
    deploy::DeploymentPlan,
    config::portable::ConfigurationPreview,
)> {
    let expected = config::portable::fingerprint(root)?;
    let settings = config::manager_settings(root, settings)?;
    let mut preview = Vec::new();
    let files = config::portable::prepare_portable_mode(
        root,
        settings,
        replace,
        false,
        Some(&mut preview),
    )?;
    if config::portable::fingerprint(root)? != expected {
        return Err(AppError::new(
            "stale_preview",
            "配置在预览后改变，请重新预览。",
            "config",
        ));
    }
    Ok((
        files,
        config::portable::ConfigurationPreview { files: preview },
    ))
}
pub fn execute(plan: deploy::DeploymentPlan) -> Result<deploy::DeploymentStatus> {
    #[cfg(not(test))]
    if crate::platform::app_root()? != plan.preview.root {
        return Err(AppError::new(
            "stale_preview",
            "配置位置已改变，请重新预览。",
            "setup",
        ));
    }
    deploy::execute(plan)
}

#[cfg(test)]
mod transaction_tests {
    use super::*;
    fn core(root: &Path) {
        let mut files = config::runtime_files(config::Language::English).unwrap();
        #[cfg(target_os = "windows")]
        mpv::fixture_player(root);
        files.push(deploy::Payload {
            path: ".mpvkit/settings.json".into(),
            bytes: serde_json::to_vec(&config::portable::State::default()).unwrap(),
        });
        for name in crate::components::ASSETS
            .iter()
            .flat_map(|a| crate::components::required_paths(a.id))
        {
            files.push(deploy::Payload {
                path: (*name).into(),
                bytes: b"fixture".to_vec(),
            });
        }
        deploy::execute(
            deploy::prepare_install(
                root,
                files,
                false,
                std::collections::BTreeMap::from([("mpv".into(), "fixture".into())]),
            )
            .unwrap(),
        )
        .unwrap();
    }
    #[test]
    fn draft_preview_is_read_only_and_apply_requires_components_and_fresh_files() {
        let root = std::env::temp_dir().join(format!("mpvkit-draft-{}", deploy::operation_id()));
        let settings = config::Settings::default();
        let preview = config::portable::preview(&root, &settings, false).unwrap();
        assert_eq!(preview.files.len(), 4);
        assert!(
            preview
                .files
                .iter()
                .all(|f| f.before.is_empty() && f.modified_at.is_none())
        );
        assert!(!root.exists());
        assert_eq!(
            preview_draft(&root, settings.clone(), false)
                .err()
                .unwrap()
                .code,
            "components_required"
        );
        core(&root);
        let (plan, _) = preview_draft(&root, settings.clone(), false).unwrap();
        execute(plan).unwrap();
        let (plan, preview) = preview_draft(&root, settings.clone(), false).unwrap();
        assert!(
            preview
                .files
                .iter()
                .all(|f| f.retained && f.modified_at.is_some())
        );
        let input = root.join("input.conf");
        let original = std::fs::read(&input).unwrap();
        std::fs::write(&input, "SPACE ignore\n").unwrap();
        assert_eq!(execute(plan).unwrap_err().code, "stale_preview");
        std::fs::write(input, original).unwrap();
        let (plan, _) = preview_draft(&root, settings.clone(), false).unwrap();
        std::fs::remove_file(root.join("scripts/thumbfast.lua")).unwrap();
        assert!(execute(plan).is_err());
        assert_eq!(
            preview_draft(&root, settings.clone(), false)
                .err()
                .unwrap()
                .code,
            "components_required"
        );
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn newer_preset_blocks_manager_and_playback_writes_and_invalidates_pending_plans() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("mpv");
        core(&root);
        let draft = || preview_draft(&root, Default::default(), true);
        execute(draft().unwrap().0).unwrap();
        let pending = draft().unwrap().0;
        let mut manifest = deploy::status(&root).unwrap().manifest.unwrap();
        manifest.preset_revision = Some(config::PRESET_REVISION + 1);
        let record = root.join(".mpvkit/install.json");
        let bytes = serde_json::to_vec(&manifest).unwrap();
        std::fs::write(&record, &bytes).unwrap();
        assert_eq!(execute(pending).unwrap_err().code, "stale_preview");
        assert_eq!(draft().err().unwrap().code, "newer_preset");
        let state = config::portable::read_state(&root).unwrap();
        assert_eq!(
            crate::preferences::save(
                &root,
                crate::preferences::Update::Autoplay(false),
                state.revision,
                &manifest.installation_id
            )
            .unwrap_err()
            .code,
            "newer_preset"
        );
        assert_eq!(std::fs::read(record).unwrap(), bytes);
        assert_eq!(
            config::portable::read_state(&root).unwrap().settings,
            state.settings
        );
    }

    #[test]
    fn complete_removal_rejects_changed_script_then_removes_reviewed_root() {
        let root =
            std::env::temp_dir().join(format!("mpvkit-files-only-{}", deploy::operation_id()));
        core(&root);
        execute(preview_draft(&root, Default::default(), false).unwrap().0).unwrap();
        let report = serde_json::to_value(status(&root).unwrap()).unwrap();
        assert!(report.get("integration").is_none());
        assert!(report.get("integrationEnabled").is_none());
        let state = serde_json::to_value(config::portable::read_state(&root).unwrap()).unwrap();
        assert!(state.get("integrationEnabled").is_none());
        let helper = root.join("scripts/mpvkit.lua");
        let original = std::fs::read(&helper).unwrap();
        let stale = crate::removal::prepare(&root).unwrap();
        std::fs::write(&helper, "changed").unwrap();
        assert_eq!(stale.validate().unwrap_err().code, "stale_preview");
        std::fs::write(&helper, original).unwrap();
        std::fs::write(root.join("private.txt"), "mine").unwrap();
        std::fs::create_dir(root.join("watch_later")).unwrap();
        std::fs::write(root.join("watch_later/position"), "start=10").unwrap();
        let plan = crate::removal::prepare(&root).unwrap();
        plan.validate().unwrap();
        crate::removal::execute(&plan).unwrap();
        assert!(!root.exists());
    }
}
