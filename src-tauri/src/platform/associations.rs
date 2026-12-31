use super::{VIDEO_FORMATS, command, video_status};
use crate::{
    error::{AppError, Result},
    mpv::capture_command,
};
use std::{
    path::Path,
    time::{Duration, Instant},
};

const PLAYER: &str = "mpv.desktop";

#[derive(Clone, serde::Serialize)]
pub struct Preview {
    pub id: String,
    current: Vec<(&'static str, String)>,
    #[serde(skip)]
    created: Instant,
    #[serde(skip)]
    fingerprint: Option<String>,
}

fn failure() -> AppError {
    AppError::new(
        "video_defaults",
        "无法确认全部视频关联，请在系统设置中检查。",
        "integration",
    )
}

fn xdg(args: &[&str]) -> Result<String> {
    let mut cmd = command(Path::new("/usr/bin/xdg-mime"));
    cmd.args(args);
    if cfg!(debug_assertions) && std::env::var_os("MPVKIT_TEST_MODE").is_some_and(|v| v == "1") {
        let root = super::default_root()?;
        cmd.env("HOME", &root)
            .env("XDG_CONFIG_HOME", root.join("config"))
            .env("XDG_DATA_HOME", root.join("data"));
    }
    capture_command(cmd, Duration::from_secs(3)).map_err(|_| failure())
}

fn current() -> Result<Vec<(&'static str, String)>> {
    if !Path::new("/usr/bin/mpv").is_file()
        || !Path::new("/usr/share/applications/mpv.desktop").is_file()
    {
        return Err(failure());
    }
    VIDEO_FORMATS
        .iter()
        .map(|&(ext, mime)| {
            let app = xdg(&["query", "default", mime])?;
            let app = app.trim();
            if app.len() > 255
                || (!app.is_empty()
                    && (!app.ends_with(".desktop") || app.contains(['/', '\n', '\r'])))
            {
                return Err(failure());
            }
            Ok((ext, app.to_owned()))
        })
        .collect()
}

pub fn video_default() -> Option<&'static str> {
    let apps = current().ok()?;
    Some(video_status(
        apps.iter().filter(|(_, app)| app == PLAYER).count(),
    ))
}

fn fingerprint() -> Result<Option<String>> {
    let directory = if cfg!(debug_assertions)
        && std::env::var_os("MPVKIT_TEST_MODE").is_some_and(|v| v == "1")
    {
        super::default_root()?.join("config")
    } else {
        super::xdg_directory("XDG_CONFIG_HOME", ".config")?
    };
    crate::deploy::file_hash(&directory.join("mimeapps.list"))
}

pub fn preview() -> Result<Preview> {
    Ok(Preview {
        fingerprint: fingerprint()?,
        id: crate::deploy::operation_id(),
        current: current()?,
        created: Instant::now(),
    })
}

impl Preview {
    pub fn apply(self) -> Result<()> {
        if self.created.elapsed() > Duration::from_secs(300)
            || current()? != self.current
            || fingerprint()? != self.fingerprint
        {
            return Err(AppError::new(
                "stale_preview",
                "默认应用已变化，请重新确认。",
                "integration",
            ));
        }
        let mut args = vec!["default", PLAYER];
        for ((_, app), (_, mime)) in self.current.iter().zip(VIDEO_FORMATS) {
            if app != PLAYER {
                args.push(mime);
            }
        }
        if args.len() > 2 {
            let result = xdg(&args);
            if video_default() != Some("all") || result.is_err() {
                return Err(failure());
            }
        }
        Ok(())
    }
}

#[test]
#[ignore = "isolated XDG directories in a disposable Arch installation"]
fn video_associations_require_fresh_preview() {
    assert_eq!(std::env::var("MPVKIT_TEST_MODE").as_deref(), Ok("1"));
    let root = super::default_root().unwrap();
    std::fs::create_dir_all(root.join("config")).unwrap();
    let path = root.join("config/mimeapps.list");
    let initial = "[Default Applications]\nvideo/mp4=other.desktop;\naudio/mpeg=other.desktop;\nimage/png=other.desktop;\n";
    std::fs::create_dir_all(root.join("data/applications")).unwrap();
    std::fs::copy(
        "/usr/share/applications/mpv.desktop",
        root.join("data/applications/other.desktop"),
    )
    .unwrap();
    std::fs::write(&path, initial).unwrap();
    let plan = preview().unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), initial);
    assert_eq!(plan.current[0].1, "other.desktop");
    std::fs::write(&path, initial.replace("video/mp4=other", "video/mp4=mpv")).unwrap();
    assert_eq!(plan.apply().unwrap_err().code, "stale_preview");
    std::fs::write(&path, initial).unwrap();
    let unchanged_defaults = preview().unwrap();
    std::fs::write(&path, format!("{initial}# changed\n")).unwrap();
    assert_eq!(
        unchanged_defaults.apply().unwrap_err().code,
        "stale_preview"
    );
    preview().unwrap().apply().unwrap();
    assert_eq!(video_default(), Some("all"));
    for mime in ["audio/mpeg", "image/png"] {
        assert_eq!(
            xdg(&["query", "default", mime]).unwrap().trim(),
            "other.desktop"
        );
    }
}
