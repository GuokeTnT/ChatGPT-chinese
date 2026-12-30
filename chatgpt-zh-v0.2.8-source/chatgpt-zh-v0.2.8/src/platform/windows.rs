use std::path::{Path, PathBuf};

use crate::model::{ClientKind, InstallKind, RawInstall};

fn has_archive(app_dir: &Path) -> bool {
    app_dir.join("resources").join("webview.asar").is_file()
        || app_dir.join("resources").join("app.asar").is_file()
}

fn infer_kind(text: &str) -> ClientKind {
    if text.to_ascii_lowercase().contains("chatgpt") {
        ClientKind::ChatGpt
    } else {
        ClientKind::Codex
    }
}

/// Accepts an app directory, a portable root, a package root, or an executable.
pub fn normalize_app_dir(input: &Path) -> Option<PathBuf> {
    let candidates = [
        input.to_path_buf(),
        input.join("app"),
        input.parent().map(Path::to_path_buf).unwrap_or_default(),
    ];
    candidates
        .into_iter()
        .find(|candidate| has_archive(candidate))
}

#[cfg(windows)]
fn uninstall_installs() -> Vec<RawInstall> {
    use winreg::enums::{
        HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY,
    };
    use winreg::RegKey;

    const PATHS: [&str; 3] = [
        r"Software\Microsoft\Windows\CurrentVersion\Uninstall",
        r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
        r"Software\Microsoft\Windows\CurrentVersion\Uninstall",
    ];
    let mut out = Vec::new();
    for (hive, path, flag) in [
        (HKEY_CURRENT_USER, PATHS[0], KEY_READ),
        (HKEY_LOCAL_MACHINE, PATHS[1], KEY_READ | KEY_WOW64_64KEY),
        (HKEY_LOCAL_MACHINE, PATHS[2], KEY_READ | KEY_WOW64_32KEY),
    ] {
        let root = RegKey::predef(hive);
        let Ok(key) = root.open_subkey_with_flags(path, flag) else {
            continue;
        };
        for name in key.enum_keys().flatten() {
            let Ok(entry) = key.open_subkey_with_flags(&name, flag) else {
                continue;
            };
            let display: String = entry.get_value("DisplayName").unwrap_or_default();
            let publisher: String = entry.get_value("Publisher").unwrap_or_default();
            let location: String = entry.get_value("InstallLocation").unwrap_or_default();
            if location.is_empty() || !publisher.to_ascii_lowercase().contains("openai") {
                continue;
            }
            let lower = display.to_ascii_lowercase();
            let kind = if lower.contains("codex") {
                ClientKind::Codex
            } else if lower.contains("chatgpt") {
                ClientKind::ChatGpt
            } else {
                continue;
            };
            let Some(app_dir) = normalize_app_dir(Path::new(&location)) else {
                continue;
            };
            let version: String = entry.get_value("DisplayVersion").unwrap_or_default();
            out.push(RawInstall {
                kind,
                version: if version.is_empty() {
                    "未知".to_owned()
                } else {
                    version
                },
                architecture: std::env::consts::ARCH.to_owned(),
                install_kind: InstallKind::Portable,
                package_id: format!("uninstall:{name}"),
                app_dir,
            });
        }
    }
    out
}

#[cfg(not(windows))]
fn uninstall_installs() -> Vec<RawInstall> {
    Vec::new()
}

fn common_installs() -> Vec<RawInstall> {
    let mut out = Vec::new();
    let Some(local) = std::env::var_os("LOCALAPPDATA") else {
        return out;
    };
    for folder in [
        "Programs/Codex",
        "Programs/ChatGPT",
        "Programs/OpenAI Codex",
        "Programs/OpenAI ChatGPT",
    ] {
        let path = PathBuf::from(&local).join(folder);
        if let Some(app_dir) = normalize_app_dir(&path) {
            let kind = infer_kind(&path.to_string_lossy());
            out.push(RawInstall {
                kind,
                version: "未知".to_owned(),
                architecture: std::env::consts::ARCH.to_owned(),
                install_kind: InstallKind::Portable,
                package_id: format!("common:{}", app_dir.display()),
                app_dir,
            });
        }
    }
    out
}

pub fn all_installs() -> Vec<RawInstall> {
    let mut all = super::msix::installed_packages();
    all.extend(uninstall_installs());
    all.extend(common_installs());
    if let Some(path) = std::env::var_os("AI_CLIENT_ZH_PATH") {
        let input = PathBuf::from(path);
        if let Some(app_dir) = normalize_app_dir(&input) {
            let kind = if input
                .to_string_lossy()
                .to_ascii_lowercase()
                .contains("codex")
            {
                ClientKind::Codex
            } else {
                infer_kind(&input.to_string_lossy())
            };
            all.push(RawInstall {
                kind,
                version: "未知".to_owned(),
                architecture: std::env::consts::ARCH.to_owned(),
                install_kind: InstallKind::Portable,
                package_id: "env:AI_CLIENT_ZH_PATH".to_owned(),
                app_dir,
            });
        }
    }
    use std::collections::HashSet;
    let mut seen = HashSet::new();
    all.retain(|raw| {
        let key = raw
            .app_dir
            .to_string_lossy()
            .replace('/', "\\")
            .to_ascii_lowercase();
        seen.insert(key)
    });
    all
}

pub fn find_executable(app_dir: &Path) -> Option<PathBuf> {
    ["ChatGPT.exe", "Codex.exe", "chatgpt.exe", "codex.exe"]
        .iter()
        .map(|name| app_dir.join(name))
        .find(|path| path.is_file())
}

/// True when the current process token is running at Low (or Untrusted)
/// integrity. Executables stored in a Low-labelled sandbox directory are
/// started by Windows at Low integrity even from a High-integrity shell; such
/// a process cannot write the user's config.toml or activate the packaged
/// ChatGPT through Explorer, COM, or WMI. A normal install outside the
/// sandbox returns false.
#[cfg(windows)]
pub fn running_at_low_integrity() -> bool {
    use core::ffi::c_void;
    use std::ptr::null_mut;

    const TOKEN_QUERY: u32 = 0x0008;
    const TOKEN_INTEGRITY_LEVEL: u32 = 25;

    #[repr(C)]
    struct SidAndAttributes {
        sid: *mut c_void,
        attributes: u32,
    }
    #[repr(C)]
    struct TokenMandatoryLabel {
        label: SidAndAttributes,
    }

    #[link(name = "advapi32")]
    extern "system" {
        fn OpenProcessToken(process: *mut c_void, access: u32, token: *mut *mut c_void) -> i32;
        fn GetTokenInformation(
            token: *mut c_void,
            class: u32,
            info: *mut c_void,
            length: u32,
            return_length: *mut u32,
        ) -> i32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> *mut c_void;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }

    unsafe {
        let mut token: *mut c_void = null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }
        let mut needed = 0u32;
        GetTokenInformation(token, TOKEN_INTEGRITY_LEVEL, null_mut(), 0, &mut needed);
        if needed == 0 {
            CloseHandle(token);
            return false;
        }
        let mut buffer = vec![0u64; (needed as usize).div_ceil(8)];
        let ok = GetTokenInformation(
            token,
            TOKEN_INTEGRITY_LEVEL,
            buffer.as_mut_ptr().cast(),
            needed,
            &mut needed,
        );
        CloseHandle(token);
        if ok == 0 {
            return false;
        }
        let label = &*(buffer.as_ptr() as *const TokenMandatoryLabel);
        if label.label.sid.is_null() {
            return false;
        }
        let sid = label.label.sid as *const u8;
        let count = *sid.add(1) as usize;
        if count == 0 {
            return false;
        }
        // SID: revision(1), sub-authority count(1), authority(6), sub-authority[count] (u32 LE)
        let sub_authority = sid.add(8) as *const u32;
        let rid = *sub_authority.add(count - 1);
        rid <= 0x1000
    }
}

#[cfg(not(windows))]
pub fn running_at_low_integrity() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn normalizes_app_and_package_roots() {
        let root = std::env::temp_dir().join(format!("ai-zh-normalize-{}", std::process::id()));
        let app = root.join("app");
        fs::create_dir_all(app.join("resources")).unwrap();
        fs::write(app.join("resources/webview.asar"), b"fixture").unwrap();
        assert_eq!(normalize_app_dir(&root).unwrap(), app);
        assert_eq!(normalize_app_dir(&app).unwrap(), app);
        assert_eq!(normalize_app_dir(&app.join("ChatGPT.exe")).unwrap(), app);
        let _ = fs::remove_dir_all(root);
    }
}
