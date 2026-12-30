use anyhow::Result;

use super::manifest::CompatibilitySummary;
use crate::core::recipe;
use crate::model::{ClientKind, REPOSITORY_URL};
use crate::util::open_external;

pub fn releases_url() -> String {
    format!("{REPOSITORY_URL}/releases")
}

pub fn open_releases() -> Result<()> {
    open_external(&releases_url())
}

/// Recipes shipped with this build. Client updates are detected locally on
/// every scan; a new client build is never patched until a matching recipe is
/// released and embedded in a newer application build.
pub fn bundled_compatibility() -> Vec<CompatibilitySummary> {
    ClientKind::ALL
        .iter()
        .map(|&kind| CompatibilitySummary {
            client: kind.id().to_owned(),
            supported_versions: recipe::recipes(kind)
                .map(|list| list.into_iter().map(|r| r.version).collect())
                .unwrap_or_default(),
            recipe_revision: 1,
        })
        .collect()
}
