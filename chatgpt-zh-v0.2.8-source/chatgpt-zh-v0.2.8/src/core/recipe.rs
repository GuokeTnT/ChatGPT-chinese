use anyhow::{bail, Context, Result};
use std::path::Path;

use crate::model::{ClientKind, Recipe, RecipeFile};

const CODEX_MANIFEST: &str = include_str!("../../patches/codex/manifest.json");
const CHATGPT_MANIFEST: &str = include_str!("../../patches/chatgpt/manifest.json");

pub fn recipes(kind: ClientKind) -> Result<Vec<Recipe>> {
    let raw = match kind {
        ClientKind::Codex => CODEX_MANIFEST,
        ClientKind::ChatGpt => CHATGPT_MANIFEST,
    };
    let parsed: RecipeFile = serde_json::from_str(raw).context("内置补丁清单无效")?;
    if parsed.schema_version != 1 {
        bail!("不支持的补丁清单版本：{}", parsed.schema_version);
    }
    if parsed.client != kind.id() {
        bail!("补丁清单 client 字段不匹配");
    }
    Ok(parsed.recipes)
}

pub fn recipe_for_version(kind: ClientKind, version: &str) -> Result<Option<Recipe>> {
    Ok(recipes(kind)?
        .into_iter()
        .find(|recipe| recipe.version == version))
}

/// The header hash is cheap to compute and pins the archive structure without
/// hashing the hundreds of megabytes of media stored behind it.
pub fn verify_recipe_archive(recipe: &Recipe, archive: &Path) -> Result<bool> {
    let index = super::asar::read_index(archive)?;
    Ok(index
        .header_hash()
        .eq_ignore_ascii_case(&recipe.archive_header_sha256))
}
