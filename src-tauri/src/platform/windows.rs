use crate::error::{AppError, Result};
use std::{
    ffi::OsString,
    fs,
    io::{self, Read},
    os::windows::{
        ffi::{OsStrExt, OsStringExt},
        fs::MetadataExt,
        io::AsRawHandle,
        process::CommandExt,
    },
    path::{Component, Path, PathBuf, Prefix},
    process::Command,
};
use windows_sys::Win32::{
    Foundation::{ERROR_BROKEN_PIPE, HANDLE},
    Storage::FileSystem::GetDriveTypeW,
    System::{Com::CoTaskMemFree, Pipes::PeekNamedPipe},
    UI::Shell::{FOLDERID_LocalAppData, KF_FLAG_DONT_VERIFY, SHGetKnownFolderPath},
};

pub(super) fn known_folder(id: &windows_sys::core::GUID) -> Result<PathBuf> {
    let mut raw = std::ptr::null_mut();
    // SAFETY: Windows allocates a NUL-terminated UTF-16 string on success.
    let result = unsafe {
        SHGetKnownFolderPath(
            id,
            KF_FLAG_DONT_VERIFY as u32,
            std::ptr::null_mut(),
            &mut raw,
        )
    };
    if result < 0 {
        return Err(AppError::new(
            "user_path",
            "无法获取本地应用数据目录。",
            "paths",
        ));
    }
    let path = unsafe {
        let mut length = 0;
        while *raw.add(length) != 0 {
            length += 1;
        }
        let value = OsString::from_wide(std::slice::from_raw_parts(raw, length));
        CoTaskMemFree(raw.cast());
        PathBuf::from(value)
    };
    Ok(path)
}

pub fn default_root() -> Result<PathBuf> {
    #[cfg(debug_assertions)]
    if std::env::var_os("MPVKIT_TEST_MODE").is_some_and(|v| v == "1") {
        let root = std::env::var_os("MPVKIT_TEST_ROOT").ok_or_else(|| {
            AppError::new(
                "test_root_required",
                "测试模式必须显式提供本地隔离目录。",
                "paths",
            )
        })?;
        let root = PathBuf::from(root);
        validate_local_path(&root)?;
        return Ok(root);
    }
    let root = known_folder(&FOLDERID_LocalAppData)?.join("io.github.mpvkit");
    validate_local_path(&root)?;
    Ok(root)
}

pub fn app_root() -> Result<PathBuf> {
    Ok(
        super::windows_mpv::config_location(&super::windows_mpv::player_path(
            std::path::Path::new(""),
        )?)?
        .directory,
    )
}

// Check the drive before touching file metadata. Never enumerate mounted volumes.
pub fn validate_local_path(path: &Path) -> Result<()> {
    let invalid = || {
        AppError::new(
            "local_path_required",
            "请使用本地磁盘上的绝对路径，不支持网络盘或目录联接。",
            "paths",
        )
    };
    let mut components = path.components();
    let drive = match components.next() {
        Some(Component::Prefix(prefix)) => match prefix.kind() {
            Prefix::Disk(drive) => drive,
            _ => return Err(invalid()),
        },
        _ => return Err(invalid()),
    };
    if components.next() != Some(Component::RootDir) {
        return Err(invalid());
    }
    let root = [drive as u16, b':' as u16, b'\\' as u16, 0];
    // SAFETY: root is a NUL-terminated drive root; this does not probe a share.
    if !matches!(unsafe { GetDriveTypeW(root.as_ptr()) }, 2 | 3) {
        return Err(invalid());
    }
    let mut current = PathBuf::new();
    for component in path.components() {
        match component {
            Component::ParentDir => return Err(invalid()),
            Component::Normal(name) if name.to_string_lossy().contains([':', '\0']) => {
                return Err(invalid());
            }
            _ => {}
        }
        current.push(component);
        match fs::symlink_metadata(&current) {
            Ok(metadata) if metadata.file_attributes() & 0x400 != 0 => return Err(invalid()),
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(_) => {
                return Err(AppError::new(
                    "path_unavailable",
                    "本地路径不可访问，请检查路径和权限。",
                    "paths",
                ));
            }
        }
    }
    Ok(())
}

pub fn command(executable: &Path) -> Command {
    let mut command = Command::new(executable);
    // CREATE_NO_WINDOW affects console allocation, not MPV's playback window.
    command.creation_flags(0x0800_0000 | 0x0000_0200);
    command
}

// Read only bytes already buffered in an anonymous pipe. No reader thread can
// remain blocked if an unexpected descendant inherits the pipe's write handle.
pub fn drain_pipe<R: Read + AsRawHandle>(pipe: &mut R, bytes: &mut Vec<u8>) -> io::Result<()> {
    loop {
        let mut available = 0;
        let ok = unsafe {
            PeekNamedPipe(
                pipe.as_raw_handle() as HANDLE,
                std::ptr::null_mut(),
                0,
                std::ptr::null_mut(),
                &mut available,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 {
            let error = io::Error::last_os_error();
            return if error.raw_os_error() == Some(ERROR_BROKEN_PIPE as i32) {
                Ok(())
            } else {
                Err(error)
            };
        }
        if available == 0 {
            return Ok(());
        }
        if bytes.len() + available as usize > 512 * 1024 {
            return Err(io::Error::other("probe output limit"));
        }
        let mut buffer = [0; 8192];
        let count = pipe.read(&mut buffer[..(available as usize).min(8192)])?;
        if count == 0 {
            return Ok(());
        }
        bytes.extend_from_slice(&buffer[..count]);
    }
}

pub fn replace_file(source: &Path, destination: &Path) -> Result<()> {
    use windows_sys::Win32::Storage::FileSystem::{
        MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW,
    };
    validate_local_path(source)?;
    validate_local_path(destination)?;
    let source: Vec<u16> = source.as_os_str().encode_wide().chain(Some(0)).collect();
    let destination: Vec<u16> = destination
        .as_os_str()
        .encode_wide()
        .chain(Some(0))
        .collect();
    let ok = unsafe {
        MoveFileExW(
            source.as_ptr(),
            destination.as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    };
    if ok == 0 {
        return Err(AppError::new(
            "replace_failed",
            "文件替换失败，可能被占用或权限不足。",
            "deploy",
        ));
    }
    Ok(())
}

pub fn playback_config(hardware_decoding: bool) -> &'static str {
    if hardware_decoding {
        "vo=gpu-next\ngpu-api=d3d11\nhwdec=auto-safe\nsub-fonts-dir=~~/fonts\nosd-fonts-dir=~~/fonts\n"
    } else {
        "vo=gpu-next\ngpu-api=d3d11\nhwdec=no\nsub-fonts-dir=~~/fonts\nosd-fonts-dir=~~/fonts\n"
    }
}

pub fn open_default_apps() -> Result<()> {
    let open = |uri| {
        open_system_uri(
            uri,
            "settings_open",
            "无法打开系统设置，请手动进入设置 → 应用 → 默认应用。",
            "integration",
        )
    };
    if let Some(uri) = super::desktop::default_apps_uri()
        && open(uri).is_ok()
    {
        return Ok(());
    }
    open("ms-settings:defaultapps")
}

pub fn open_app_installer() -> Result<()> {
    open_system_uri(
        "ms-windows-store://pdp/?ProductId=9NBLGGH4NNS1",
        "store_open",
        "无法打开 Microsoft Store，请手动安装应用安装程序。",
        "system-mpv",
    )
}

fn open_system_uri(
    target: &str,
    code: &'static str,
    message: &'static str,
    phase: &'static str,
) -> Result<()> {
    #[cfg(debug_assertions)]
    if std::env::var_os("MPVKIT_TEST_MODE").is_some_and(|v| v == "1") {
        return Ok(());
    }
    let verb: Vec<u16> = "open".encode_utf16().chain(Some(0)).collect();
    let target: Vec<u16> = target.encode_utf16().chain(Some(0)).collect();
    let result = unsafe {
        windows_sys::Win32::UI::Shell::ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            target.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            1,
        )
    };
    if result as isize <= 32 {
        return Err(AppError::new(code, message, phase));
    }
    Ok(())
}

pub fn hdr_config(hdr: crate::config::Hdr) -> &'static str {
    match hdr {
        crate::config::Hdr::Auto => {
            "target-colorspace-hint=auto\ntarget-trc=auto\ntarget-prim=auto\n"
        }
        crate::config::Hdr::On => {
            "target-colorspace-hint=yes\ntarget-trc=pq\ntarget-prim=bt.2020\n"
        }
        crate::config::Hdr::Off => {
            "target-colorspace-hint=no\ntarget-trc=bt.1886\ntarget-prim=bt.709\n"
        }
    }
}

pub fn open_repository() -> Result<()> {
    open_system_uri(
        "https://github.com/Leovikii/mpvkit",
        "repository_open",
        "无法打开浏览器。",
        "repository",
    )
}
