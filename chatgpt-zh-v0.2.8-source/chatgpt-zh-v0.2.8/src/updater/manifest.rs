use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReleaseInfo {
    pub tag: String,
    pub html_url: String,
    pub published_at: String,
    pub notes: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CompatibilitySummary {
    pub client: String,
    pub supported_versions: Vec<String>,
    pub recipe_revision: u32,
}
