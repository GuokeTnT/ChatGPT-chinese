use serde::{Deserialize, Serialize};

/// Metadata for optional external translation overlays. The bundled Codex
/// recipe activates the vendor-provided locale, so no strings are duplicated.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LanguagePack {
    pub id: String,
    pub locale: String,
    pub client: String,
    pub name: String,
    pub version: String,
    pub entries: usize,
}

pub fn builtin_locale_for(client: &str) -> Option<&'static str> {
    match client {
        "codex" => Some("zh-CN"),
        _ => None,
    }
}
