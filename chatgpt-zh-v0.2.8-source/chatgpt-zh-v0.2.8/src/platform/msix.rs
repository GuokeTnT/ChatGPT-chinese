use std::path::PathBuf;

use crate::model::{ClientKind, InstallKind, RawInstall};

const REPOSITORY: &str = r"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\Repository\Packages";
pub const OPENAI_PUBLISHER_ID: &str = "2p2nqsd0c76g0";

#[cfg(windows)]
pub fn installed_packages() -> Vec<RawInstall> {
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WOW64_64KEY};
    use winreg::RegKey;

    let mut out = Vec::new();
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let Ok(repository) = hkcu.open_subkey_with_flags(REPOSITORY, KEY_READ | KEY_WOW64_64KEY) else {
        return out;
    };
    for package_name in repository.enum_keys().flatten() {
        let Some(kind) = classify_package(&package_name) else {
            continue;
        };
        let Ok(package) =
            repository.open_subkey_with_flags(&package_name, KEY_READ | KEY_WOW64_64KEY)
        else {
            continue;
        };
        let root: String = package.get_value("PackageRootFolder").unwrap_or_default();
        if root.is_empty() {
            continue;
        }
        let parts: Vec<&str> = package_name.split('_').collect();
        if parts.len() < 4 {
            continue;
        }
        let app_dir = PathBuf::from(&root).join("app");
        if !app_dir.join("resources").is_dir() {
            continue;
        }
        out.push(RawInstall {
            kind,
            version: parts[1].to_owned(),
            architecture: parts[2].to_owned(),
            install_kind: InstallKind::Msix,
            package_id: package_name.clone(),
            app_dir,
        });
    }
    out
}

#[cfg(not(windows))]
pub fn installed_packages() -> Vec<RawInstall> {
    Vec::new()
}

pub fn classify_package(package_name: &str) -> Option<ClientKind> {
    if !package_name.ends_with(OPENAI_PUBLISHER_ID) {
        return None;
    }
    if package_name.starts_with("OpenAI.Codex_") {
        Some(ClientKind::Codex)
    } else if package_name.starts_with("OpenAI.ChatGPT") {
        Some(ClientKind::ChatGpt)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_identity_is_not_taken_from_process_name() {
        assert_eq!(
            classify_package("OpenAI.Codex_26.1218.14179.0_x64__2p2nqsd0c76g0"),
            Some(ClientKind::Codex)
        );
        assert_eq!(
            classify_package("OpenAI.ChatGPT-Desktop_1.2.3_x64__2p2nqsd0c76g0"),
            Some(ClientKind::ChatGpt)
        );
        assert_eq!(
            classify_package("OpenAI.Codex_26.1_x64__otherpublisher"),
            None
        );
    }
}
