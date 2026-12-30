use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const APP_NAME: &str = "ChatGPT 汉化助手";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
/// Public repository (used for the "项目主页" links and the `/releases` suffix).
pub const REPOSITORY_URL: &str = "https://github.com/GuokeTnT/ChatGPT-chinese";
/// Exact GitHub page shown on the community page.
pub const REPOSITORY_PAGE_URL: &str = "https://github.com/GuokeTnT/ChatGPT-chinese/tree/main";
/// Beginner guide ("新手必看").
pub const GUIDE_URL: &str = "https://eztalk.cc/docs/doc-dny1t6sh1702";
/// Localization community ("汉化交流群").
pub const COMMUNITY_URL: &str = "https://eztalk.cc/docs/doc-dny1rvyxrcu1";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClientKind {
    Codex,
    ChatGpt,
}

impl ClientKind {
    pub const ALL: [ClientKind; 2] = [ClientKind::Codex, ClientKind::ChatGpt];

    pub fn id(self) -> &'static str {
        match self {
            Self::Codex => "codex",
            Self::ChatGpt => "chatgpt",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            // OpenAI now ships the Codex experience inside the ChatGPT desktop
            // client. The internal adapter identifier stays stable for recipes.
            Self::Codex => "ChatGPT 桌面版",
            Self::ChatGpt => "ChatGPT（旧适配器）",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InstallKind {
    Msix,
    Portable,
}

impl InstallKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Msix => "Microsoft Store · MSIX",
            Self::Portable => "普通安装版",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SupportLevel {
    /// A recipe is bundled, its archive fingerprint matches and offline patching is ready.
    Ready,
    /// A recipe exists for evaluation but has not been verified for unattended use.
    Experimental,
    /// The client can be identified and inspected, but no localization patch is shipped.
    DetectOnly,
    /// The client was found but this build is not covered by a trusted recipe.
    Unsupported,
    NotInstalled,
}

impl SupportLevel {
    pub fn label(self) -> &'static str {
        match self {
            Self::Ready => "已适配",
            Self::Experimental => "实验性",
            Self::DetectOnly => "仅检测分析",
            Self::Unsupported => "暂不适配",
            Self::NotInstalled => "未检测到",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ClientInfo {
    pub kind: ClientKind,
    pub installed: bool,
    pub version: String,
    pub build: Option<String>,
    pub architecture: String,
    pub install_kind: Option<InstallKind>,
    /// Full MSIX package identity, used for reliable official activation.
    pub package_id: Option<String>,
    pub app_dir: Option<PathBuf>,
    pub executable: Option<PathBuf>,
    pub resources_dir: Option<PathBuf>,
    pub running_pids: Vec<u32>,
    pub support: SupportLevel,
    pub recipe_id: Option<String>,
    pub detail: String,
    pub patched: bool,
    pub runtime_app_dir: Option<PathBuf>,
}

impl ClientInfo {
    pub fn empty(kind: ClientKind) -> Self {
        Self {
            kind,
            installed: false,
            version: "—".to_owned(),
            build: None,
            architecture: "—".to_owned(),
            install_kind: None,
            package_id: None,
            app_dir: None,
            executable: None,
            resources_dir: None,
            running_pids: Vec::new(),
            support: SupportLevel::NotInstalled,
            recipe_id: None,
            detail: "未发现官方客户端。".to_owned(),
            patched: false,
            runtime_app_dir: None,
        }
    }

    pub fn is_running(&self) -> bool {
        !self.running_pids.is_empty()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RawInstall {
    pub kind: ClientKind,
    pub version: String,
    pub architecture: String,
    pub install_kind: InstallKind,
    pub package_id: String,
    pub app_dir: PathBuf,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Replacement {
    pub find: String,
    pub replace_with: String,
    #[serde(default = "one")]
    pub expected_count: usize,
    pub description: String,
}

fn one() -> usize {
    1
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FilePatch {
    /// Path inside the ASAR archive, using forward slashes.
    pub path: String,
    pub original_sha256: String,
    pub patched_sha256: String,
    pub replacements: Vec<Replacement>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Recipe {
    pub id: String,
    pub version: String,
    pub build: String,
    pub archive: String,
    pub archive_header_sha256: String,
    pub executable: String,
    pub executable_marker: String,
    pub title: String,
    pub summary: String,
    pub verification: String,
    pub files: Vec<FilePatch>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RecipeFile {
    pub schema_version: u32,
    pub client: String,
    pub recipes: Vec<Recipe>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MarkerChange {
    pub scope: String,
    pub key: String,
    pub previous: Option<String>,
    pub applied: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InstallRecord {
    pub client: ClientKind,
    pub version: String,
    pub recipe_id: String,
    pub source_app_dir: PathBuf,
    pub runtime_app_dir: PathBuf,
    pub installed_at: u64,
    /// Original localeOverride, if any. `None` means the key was absent.
    pub locale_previous: Option<String>,
    pub locale_changed: bool,
    pub skip_requested: bool,
    pub marker_changes: Vec<MarkerChange>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct AppSettings {
    /// Experimental: pre-seed the local Codex welcome wizard completion markers.
    pub skip_onboarding: bool,
    pub launch_after_apply: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct PersistedState {
    pub settings: AppSettings,
    pub installations: Vec<InstallRecord>,
}

#[derive(Clone, Debug)]
pub struct ProgressUpdate {
    pub percent: f32,
    pub title: String,
    pub detail: String,
}

#[derive(Clone, Debug)]
pub struct ApplyOptions {
    pub skip_onboarding: bool,
}

#[derive(Clone, Debug)]
pub struct ApplyReport {
    pub record: InstallRecord,
    pub files_copied: usize,
    pub bytes_copied: u64,
    pub elapsed_ms: u128,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn community_links_match_the_published_destinations() {
        assert_eq!(
            REPOSITORY_PAGE_URL,
            "https://github.com/GuokeTnT/ChatGPT-chinese/tree/main"
        );
        assert_eq!(
            REPOSITORY_URL,
            "https://github.com/GuokeTnT/ChatGPT-chinese"
        );
        assert!(REPOSITORY_PAGE_URL.starts_with(REPOSITORY_URL));
        assert_eq!(GUIDE_URL, "https://eztalk.cc/docs/doc-dny1t6sh1702");
        assert_eq!(COMMUNITY_URL, "https://eztalk.cc/docs/doc-dny1rvyxrcu1");
        for url in [REPOSITORY_PAGE_URL, GUIDE_URL, COMMUNITY_URL] {
            assert!(url.starts_with("https://"), "{url} must be HTTPS");
        }
    }
}
