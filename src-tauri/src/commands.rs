use crate::{
    error::{AppError, Result},
    platform,
};
use std::sync::Mutex;
use tauri::State;

fn lock<'a, T>(state: &'a Mutex<T>, phase: &'static str) -> Result<std::sync::MutexGuard<'a, T>> {
    state
        .lock()
        .map_err(|_| AppError::new("state_unavailable", "操作状态不可用，请重启应用。", phase))
}
async fn blocking<T: Send + 'static>(
    phase: &'static str,
    message: &'static str,
    work: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|_| AppError::new("worker_failed", message, phase))?
}

enum PendingOperation {
    #[cfg(target_os = "linux")]
    Defaults(platform::associations::Preview),
    Deployment(Box<crate::deploy::DeploymentPlan>),
    Recovery(Box<crate::deploy::RecoveryPlan>),
    Task(Box<crate::tasks::Plan>),
}

impl PendingOperation {
    fn id(&self) -> &str {
        match self {
            #[cfg(target_os = "linux")]
            Self::Defaults(plan) => &plan.id,
            Self::Deployment(plan) => &plan.preview.id,
            Self::Recovery(plan) => &plan.preview.id,
            Self::Task(plan) => match plan.as_ref() {
                crate::tasks::Plan::Install { files, .. } => &files.preview.id,
                crate::tasks::Plan::Core { id, .. } | crate::tasks::Plan::Remove { id, .. } => id,
            },
        }
    }
}

#[derive(Default)]
pub struct PendingDeployment(Mutex<Option<PendingOperation>>);

#[tauri::command]
pub async fn preview_recovery(
    state: State<'_, PendingDeployment>,
) -> Result<crate::deploy::DeploymentPreview> {
    let root = platform::app_root()?;
    let plan = blocking("deploy", "恢复预览异常结束。", move || {
        crate::deploy::prepare_recovery(&root)
    })
    .await?;
    let preview = plan.preview.clone();
    *lock(&state.0, "deploy")? = Some(PendingOperation::Recovery(Box::new(plan)));
    Ok(preview)
}

#[tauri::command]
pub async fn apply_deployment(
    preview_id: String,
    on_progress: Option<tauri::ipc::JavaScriptChannelId>,
    remove_core: Option<bool>,
    webview: tauri::Webview,
    state: State<'_, PendingDeployment>,
    job: State<'_, ComponentJob>,
) -> Result<crate::tasks::Outcome> {
    let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let operation = {
        let mut pending = lock(&state.0, "deploy")?;
        if pending.as_ref().is_none_or(|op| op.id() != preview_id) {
            return Err(AppError::new(
                "stale_preview",
                "没有匹配的部署预览，请重新预览。",
                "deploy",
            ));
        }
        {
            let mut current = lock(&job.0, "components")?;
            if current.is_some() {
                return Err(AppError::new(
                    "download_busy",
                    "已有安装任务。",
                    "components",
                ));
            }
            *current = Some(cancel.clone());
        }
        pending.take().expect("checked operation")
    };
    let on_progress =
        on_progress.map(|id| id.channel_on::<_, crate::components::Progress>(webview));
    let result = blocking(
        "deploy",
        "维护任务异常结束，请重新检查恢复状态。",
        move || {
            let kind = match &operation {
                #[cfg(target_os = "linux")]
                PendingOperation::Defaults(_) => "video-defaults",
                PendingOperation::Deployment(_) => "save",
                PendingOperation::Recovery(_) => "recover",
                PendingOperation::Task(_) => "task",
            };
            let started = std::time::Instant::now();
            crate::logging::record(&preview_id, kind, "apply", "started", None, None, 0);
            let result =
                match operation {
                    #[cfg(target_os = "linux")]
                    PendingOperation::Defaults(plan) => plan
                        .apply()
                        .map(|_| crate::tasks::Outcome { stages: vec![] }),
                    PendingOperation::Deployment(plan) => crate::setup::execute(*plan)
                        .map(|_| crate::tasks::Outcome { stages: vec![] }),
                    PendingOperation::Recovery(plan) => crate::deploy::recover(*plan)
                        .map(|_| crate::tasks::Outcome { stages: vec![] }),
                    PendingOperation::Task(plan) => crate::tasks::execute(
                        *plan,
                        remove_core.unwrap_or(false),
                        &cancel,
                        &mut |progress| {
                            if let Some(channel) = &on_progress {
                                let _ = channel.send(progress);
                            }
                        },
                    ),
                };
            let status = match &result {
                Ok(outcome) if outcome.stages.iter().all(|s| s.success) => "success",
                Ok(_) => "partial",
                Err(_) => "failed",
            };
            crate::logging::record(
                &preview_id,
                kind,
                "apply",
                status,
                result.as_ref().err().map(|e| e.code),
                None,
                started.elapsed().as_millis() as u64,
            );
            result
        },
    )
    .await;
    *lock(&job.0, "components")? = None;
    result
}

#[derive(Default)]
pub struct ComponentJob(Mutex<Option<std::sync::Arc<std::sync::atomic::AtomicBool>>>);

#[tauri::command]
pub fn component_sources() -> &'static [crate::components::Asset] {
    crate::components::ASSETS
}

#[tauri::command]
pub fn cancel_component_download(state: State<'_, ComponentJob>) -> Result<()> {
    let job = lock(&state.0, "components")?;
    if let Some(cancel) = job.as_ref() {
        cancel.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    Ok(())
}

#[tauri::command]
pub async fn preview_install(
    settings: crate::config::Settings,
    reapply: Option<bool>,
    language: crate::config::Language,
    state: State<'_, PendingDeployment>,
) -> Result<crate::tasks::Preview> {
    let root = platform::app_root()?;
    let plan = blocking(
        "components",
        "安装预览异常结束，安装目录未改变。",
        move || crate::tasks::prepare_install(&root, settings, reapply.unwrap_or(false), language),
    )
    .await?;
    let preview = plan.preview();
    *lock(&state.0, "components")? = Some(PendingOperation::Task(Box::new(plan)));
    Ok(preview)
}

#[tauri::command]
pub fn discard_deployment(state: State<'_, PendingDeployment>) -> Result<()> {
    lock(&state.0, "deploy")?.take();
    Ok(())
}

#[tauri::command]
pub async fn read_settings() -> Result<crate::config::Settings> {
    let root = platform::app_root()?;
    blocking("config", "读取设置异常结束。", move || {
        crate::config::read(&root)
    })
    .await
}
#[tauri::command]
pub async fn preview_settings(
    settings: crate::config::Settings,
    replace_manual: bool,
    state: State<'_, PendingDeployment>,
) -> Result<(
    crate::deploy::DeploymentPreview,
    crate::config::portable::ConfigurationPreview,
)> {
    let root = platform::app_root()?;
    let (plan, configuration) = blocking("config", "设置预览异常结束。", move || {
        crate::setup::preview_draft(&root, settings, replace_manual)
    })
    .await?;
    let preview = plan.preview.clone();
    *lock(&state.0, "config")? = Some(PendingOperation::Deployment(Box::new(plan)));
    Ok((preview, configuration))
}

#[tauri::command]
pub async fn preview_removal(state: State<'_, PendingDeployment>) -> Result<crate::tasks::Preview> {
    let root = platform::app_root()?;
    let plan = blocking("remove", "无法准备卸载。", move || {
        crate::tasks::prepare_remove(&root)
    })
    .await?;
    let preview = plan.preview();
    *lock(&state.0, "remove")? = Some(PendingOperation::Task(Box::new(plan)));
    Ok(preview)
}
#[tauri::command]
pub async fn preview_core(
    action: String,
    state: State<'_, PendingDeployment>,
) -> Result<crate::tasks::Preview> {
    let plan = blocking("system-mpv", "核心预览异常结束。", move || {
        crate::tasks::prepare_core(&platform::app_root()?, action)
    })
    .await?;
    let preview = plan.preview();
    *lock(&state.0, "system-mpv")? = Some(PendingOperation::Task(Box::new(plan)));
    Ok(preview)
}
#[tauri::command]
pub async fn open_logs_directory() -> Result<()> {
    blocking("logs", "无法打开日志目录。", || {
        platform::desktop::open_directory(&crate::logging::directory()?)
    })
    .await
}
#[tauri::command]
pub async fn log_problem(code: String, phase: String) {
    let _ =
        tauri::async_runtime::spawn_blocking(move || crate::logging::problem(&code, &phase)).await;
}
#[tauri::command]
pub fn logs_available() -> bool {
    crate::logging::available()
}

#[tauri::command]
pub async fn video_default() -> Option<&'static str> {
    tauri::async_runtime::spawn_blocking(platform::video_default)
        .await
        .ok()
        .flatten()
}

#[cfg(target_os = "linux")]
#[tauri::command]
pub async fn preview_video_defaults(
    state: State<'_, PendingDeployment>,
) -> Result<platform::associations::Preview> {
    let plan = blocking(
        "integration",
        "无法读取默认应用。",
        platform::associations::preview,
    )
    .await?;
    *lock(&state.0, "integration")? = Some(PendingOperation::Defaults(plan.clone()));
    Ok(plan)
}

#[tauri::command]
pub async fn open_default_apps() -> Result<()> {
    blocking("desktop", "无法打开系统链接。", platform::open_default_apps).await
}
#[cfg(target_os = "windows")]
#[tauri::command]
pub async fn open_app_installer() -> Result<()> {
    blocking(
        "desktop",
        "无法打开系统链接。",
        platform::open_app_installer,
    )
    .await
}

#[tauri::command]
pub async fn setup_status() -> Result<crate::setup::Report> {
    blocking("setup", "无法检查安装状态。", || {
        let result = crate::setup::display_status();
        if let Err(e) = &result {
            crate::logging::problem(e.code, e.phase);
        } else {
            crate::logging::recovered();
        }
        result
    })
    .await
}
#[tauri::command]
pub async fn read_app_settings() -> Result<crate::app_settings::AppSettings> {
    blocking("settings", "无法读取应用设置。", || {
        crate::app_settings::read(&platform::default_root()?)
    })
    .await
}
#[tauri::command]
pub async fn save_app_settings(
    settings: crate::app_settings::AppSettings,
) -> Result<crate::app_settings::AppSettings> {
    blocking("settings", "无法保存应用设置。", move || {
        crate::app_settings::save(&platform::default_root()?, settings)
    })
    .await
}
#[tauri::command]
pub async fn desktop_environment(
    theme_only: Option<bool>,
) -> Result<platform::desktop::Environment> {
    use platform::desktop;
    let languages = move || {
        if theme_only == Some(true) {
            Vec::new()
        } else {
            desktop::system_languages()
        }
    };
    #[cfg(target_os = "windows")]
    return blocking("desktop", "无法读取桌面环境。", move || {
        Ok(desktop::environment(languages()))
    })
    .await;
    #[cfg(target_os = "linux")]
    {
        let (languages, portal) = blocking("desktop", "无法读取桌面环境。", move || {
            Ok((languages(), desktop::portal_color_scheme()))
        })
        .await?;
        // GTK settings belong to the main context. Reuse the portal reply when applying the theme.
        gtk::glib::MainContext::default()
            .spawn(async move { desktop::environment(languages, portal) })
            .await
            .map_err(|_| AppError::new("worker_failed", "无法读取桌面主题。", "desktop"))
    }
}
#[tauri::command]
pub fn apply_appearance(window: tauri::WebviewWindow) -> Result<platform::Appearance> {
    Ok(platform::appearance::apply(&window))
}
#[tauri::command]
pub async fn open_config_directory() -> Result<()> {
    blocking("paths", "无法打开目录。", || {
        let root = platform::app_root()?;
        platform::desktop::open_directory(&crate::config::directory(&root)?)
    })
    .await
}
#[tauri::command]
pub fn app_information() -> serde_json::Value {
    serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"platform":std::env::consts::OS})
}
#[tauri::command]
pub async fn open_repository() -> Result<()> {
    blocking("desktop", "无法打开系统链接。", platform::open_repository).await
}
