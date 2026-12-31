use crate::error::{AppError, Result};
use serde::Serialize;
use std::path::Path;
use windows_sys::Win32::{
    Globalization::*,
    System::Registry::*,
    UI::{Accessibility::*, Shell::*, WindowsAndMessaging::*},
};

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
fn text(s: &[u16]) -> String {
    String::from_utf16_lossy(&s[..s.iter().position(|x| *x == 0).unwrap_or(s.len())])
}
fn dword(hive: HKEY, key: &str, name: &str) -> Option<u32> {
    let mut value = 0u32;
    let mut size = 4;
    let ok = unsafe {
        RegGetValueW(
            hive,
            wide(key).as_ptr(),
            wide(name).as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&mut value as *mut u32).cast(),
            &mut size,
        )
    };
    (ok == 0).then_some(value)
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Environment {
    pub languages: Vec<String>,
    pub dark: bool,
    pub high_contrast: bool,
    pub material_allowed: bool,
}
pub fn system_languages() -> Vec<String> {
    let (mut count, mut length) = (0, 0);
    unsafe {
        GetUserPreferredUILanguages(
            MUI_LANGUAGE_NAME,
            &mut count,
            std::ptr::null_mut(),
            &mut length,
        );
    }
    let mut languages = Vec::new();
    if length > 0 && length <= 65536 {
        let mut buffer = vec![0u16; length as usize];
        if unsafe {
            GetUserPreferredUILanguages(
                MUI_LANGUAGE_NAME,
                &mut count,
                buffer.as_mut_ptr(),
                &mut length,
            )
        } != 0
        {
            languages = buffer
                .split(|x| *x == 0)
                .filter(|s| !s.is_empty())
                .map(String::from_utf16_lossy)
                .collect();
        }
    }
    languages
}
pub fn environment(languages: Vec<String>) -> Environment {
    let mut contrast = HIGHCONTRASTW {
        cbSize: std::mem::size_of::<HIGHCONTRASTW>() as u32,
        ..Default::default()
    };
    unsafe {
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            contrast.cbSize,
            (&mut contrast as *mut HIGHCONTRASTW).cast(),
            0,
        );
    }
    let high_contrast = contrast.dwFlags & HCF_HIGHCONTRASTON != 0;
    let personalize = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
    let dark = dword(HKEY_CURRENT_USER, personalize, "AppsUseLightTheme") == Some(0);
    let mut power = windows_sys::Win32::System::Power::SYSTEM_POWER_STATUS::default();
    let power_ok =
        unsafe { windows_sys::Win32::System::Power::GetSystemPowerStatus(&mut power) } != 0;
    let supported_build = build_number() >= 22621;
    Environment {
        languages,
        dark,
        high_contrast,
        material_allowed: supported_build
            && !high_contrast
            && dword(HKEY_CURRENT_USER, personalize, "EnableTransparency") == Some(1)
            && power_ok
            && power.SystemStatusFlag == 0
            && unsafe { GetSystemMetrics(SM_REMOTESESSION) } == 0,
    }
}
fn build_number() -> u32 {
    let mut build_buffer = [0u16; 32];
    let mut build_size = 64u32;
    let build_ok = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            wide(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion").as_ptr(),
            wide("CurrentBuildNumber").as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            build_buffer.as_mut_ptr().cast(),
            &mut build_size,
        )
    } == 0;
    if build_ok {
        text(&build_buffer).parse().unwrap_or(0)
    } else {
        0
    }
}

fn supports_deep_link(build: u32, patch: u32) -> bool {
    match build {
        22000 => patch >= 1817,
        22621 => patch >= 1555,
        _ => build >= 22631,
    }
}

pub(super) fn default_apps_uri() -> Option<&'static str> {
    let patch = dword(
        HKEY_LOCAL_MACHINE,
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "UBR",
    )
    .unwrap_or(0);
    if !supports_deep_link(build_number(), patch) {
        return None;
    }
    for (hive, uri) in [
        (
            HKEY_LOCAL_MACHINE,
            "ms-settings:defaultapps?registeredAppMachine=MPV%20Player",
        ),
        (
            HKEY_CURRENT_USER,
            "ms-settings:defaultapps?registeredAppUser=MPV%20Player",
        ),
    ] {
        let mut size = 0;
        if unsafe {
            RegGetValueW(
                hive,
                wide(r"SOFTWARE\RegisteredApplications").as_ptr(),
                wide("MPV Player").as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                &mut size,
            )
        } == 0
            && size > 2
        {
            return Some(uri);
        }
    }
    None
}

pub fn video_default() -> Option<&'static str> {
    let player = super::core::player_path(&super::default_root().ok()?).ok()?;
    let mut count = 0;
    for (ext, _) in super::VIDEO_FORMATS {
        let mut buffer = vec![0u16; 32768];
        let mut size = buffer.len() as u32;
        let result = unsafe {
            AssocQueryStringW(
                0,
                ASSOCSTR_EXECUTABLE,
                wide(ext).as_ptr(),
                wide("open").as_ptr(),
                buffer.as_mut_ptr(),
                &mut size,
            )
        };
        if result as u32 == 0x80070483 {
            continue;
        } // ERROR_NO_ASSOCIATION
        if result != 0 {
            return None;
        }
        if text(&buffer).eq_ignore_ascii_case(&player.to_string_lossy()) {
            count += 1;
        }
    }
    Some(super::video_status(count))
}

#[test]
fn default_apps_build_thresholds() {
    for (build, patch) in [(22000, 1817), (22621, 1555)] {
        assert!(!supports_deep_link(build, patch - 1));
        assert!(supports_deep_link(build, patch));
    }
    assert!(supports_deep_link(22631, 0));
    assert!(!supports_deep_link(19045, 5000));
}

pub fn open_directory(path: &Path) -> Result<()> {
    super::validate_local_path(path)?;
    if !path.is_dir() {
        return Err(AppError::new(
            "directory_missing",
            "目录尚未创建。",
            "paths",
        ));
    }
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            wide("open").as_ptr(),
            wide(&path.to_string_lossy()).as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    if result as isize <= 32 {
        return Err(AppError::new("open_failed", "无法打开目录。", "paths"));
    }
    Ok(())
}
