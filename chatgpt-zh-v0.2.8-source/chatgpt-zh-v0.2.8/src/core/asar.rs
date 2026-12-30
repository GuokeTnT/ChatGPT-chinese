use anyhow::{anyhow, bail, Context, Result};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

use super::integrity::hash_file_blocks;
use crate::model::FilePatch;
use crate::util::{hex, sha256_bytes};

const MAX_HEADER_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Clone, Debug)]
pub struct AsarIndex {
    pub header_pickle_size: u64,
    pub data_offset: u64,
    /// Exact UTF-8 JSON bytes stored in the archive's header pickle.
    pub header_json: Vec<u8>,
    pub header: Value,
    pub file_size: u64,
}

impl AsarIndex {
    pub fn header_hash(&self) -> String {
        sha256_bytes(&self.header_json)
    }

    pub fn entry(&self, path: &str) -> Result<&Value> {
        let mut node = &self.header;
        for part in path.split('/') {
            node = node
                .get("files")
                .and_then(|files| files.get(part))
                .ok_or_else(|| anyhow!("归档中不存在条目：{path}"))?;
        }
        Ok(node)
    }
}

fn read_u32(bytes: &[u8], offset: usize) -> Result<u32> {
    let slice = bytes
        .get(offset..offset + 4)
        .ok_or_else(|| anyhow!("归档头长度不足"))?;
    Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

pub fn read_index(path: &Path) -> Result<AsarIndex> {
    let file_size = std::fs::metadata(path)
        .with_context(|| format!("无法读取归档：{}", path.display()))?
        .len();
    let mut file = File::open(path)?;
    let mut first = [0_u8; 8];
    file.read_exact(&mut first)?;
    if read_u32(&first, 0)? != 4 {
        bail!("不是受支持的 Electron ASAR 文件（size pickle 无效）");
    }
    let header_pickle_size = read_u32(&first, 4)? as u64;
    if !(8..=MAX_HEADER_BYTES).contains(&header_pickle_size) || 8 + header_pickle_size > file_size {
        bail!("ASAR 头部大小异常，拒绝解析");
    }
    let mut pickle = vec![0_u8; header_pickle_size as usize];
    file.read_exact(&mut pickle)?;
    let payload_size = read_u32(&pickle, 0)? as u64;
    let string_size = read_u32(&pickle, 4)? as u64;
    if payload_size + 4 != header_pickle_size || 8 + string_size > header_pickle_size {
        bail!("ASAR 头部 Pickle 长度不一致，拒绝解析");
    }
    let header_json = pickle[8..8 + string_size as usize].to_vec();
    let header: Value = serde_json::from_slice(&header_json).context("ASAR 头部不是有效 JSON")?;
    Ok(AsarIndex {
        header_pickle_size,
        data_offset: 8 + header_pickle_size,
        header_json,
        header,
        file_size,
    })
}

fn node_u64(node: &Value, key: &str) -> Result<u64> {
    match node.get(key) {
        Some(Value::Number(n)) => n.as_u64().ok_or_else(|| anyhow!("字段 {key} 不是非负整数")),
        Some(Value::String(s)) => s.parse::<u64>().map_err(|_| anyhow!("字段 {key} 不是整数")),
        _ => Err(anyhow!("条目缺少 {key}")),
    }
}

fn find_all(haystack: &[u8], needle: &[u8]) -> Vec<usize> {
    if needle.is_empty() || needle.len() > haystack.len() {
        return Vec::new();
    }
    let mut positions = Vec::new();
    let mut start = 0;
    while start + needle.len() <= haystack.len() {
        let Some(found) = haystack[start..]
            .windows(needle.len())
            .position(|w| w == needle)
        else {
            break;
        };
        let pos = start + found;
        positions.push(pos);
        start = pos + 1;
    }
    positions
}

#[derive(Clone, Debug)]
pub struct AsarPatchResult {
    pub new_header_hash: String,
    pub old_header_hash: String,
    pub new_file_hash: String,
    pub replacements_applied: usize,
    pub integrity_blocks: usize,
}

type HeaderMutation<'a> = Option<&'a dyn Fn(&str) -> Result<()>>;

/// Patches file contents in-place. Only length-preserving patches are accepted;
/// this keeps every ASAR offset and the encoded header size unchanged, which
/// makes partial writes and offset-shift bugs much less likely.
pub fn patch_asar_file(
    path: &Path,
    patch: &FilePatch,
    header_mutation: HeaderMutation<'_>,
) -> Result<AsarPatchResult> {
    let index = read_index(path)?;
    let old_header_hash = index.header_hash();
    let entry = index.entry(&patch.path)?;
    let entry_size = node_u64(entry, "size")?;
    let relative_offset = node_u64(entry, "offset")?;
    if entry
        .get("unpacked")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        bail!("条目为 unpacked，不能在归档内原地修补");
    }
    let absolute_offset = index
        .data_offset
        .checked_add(relative_offset)
        .ok_or_else(|| anyhow!("条目偏移溢出"))?;
    let end = absolute_offset
        .checked_add(entry_size)
        .ok_or_else(|| anyhow!("条目长度溢出"))?;
    if end > index.file_size {
        bail!("条目越界：{}", patch.path);
    }

    let mut file = OpenOptions::new().read(true).write(true).open(path)?;
    file.seek(SeekFrom::Start(absolute_offset))?;
    let mut content = vec![0_u8; entry_size as usize];
    file.read_exact(&mut content)?;
    let original_hash = sha256_bytes(&content);
    if !original_hash.eq_ignore_ascii_case(&patch.original_sha256) {
        bail!("文件指纹不匹配，已拒绝修改：{}", patch.path);
    }
    let mut applied = 0_usize;
    for replacement in &patch.replacements {
        let find = replacement.find.as_bytes();
        let with = replacement.replace_with.as_bytes();
        if find.is_empty() {
            bail!("补丁查找串不能为空");
        }
        if find.len() != with.len() {
            bail!("补丁必须保持字节长度一致：{}", replacement.description);
        }
        let positions = find_all(&content, find);
        if positions.len() != replacement.expected_count {
            bail!(
                "补丁匹配数量不符（预期 {}，实际 {}）：{}",
                replacement.expected_count,
                positions.len(),
                replacement.description
            );
        }
        for pos in positions {
            content[pos..pos + with.len()].copy_from_slice(with);
            applied += 1;
        }
    }
    let new_hash = sha256_bytes(&content);
    if !new_hash.eq_ignore_ascii_case(&patch.patched_sha256) {
        bail!("补丁后的文件指纹与配方不一致，已中止写入");
    }

    file.seek(SeekFrom::Start(absolute_offset))?;
    file.write_all(&content)?;
    file.flush()?;

    // Rehash the actual bytes now on disk rather than trusting the in-memory buffer.
    let (actual_hash, blocks) =
        hash_file_blocks(&mut file, absolute_offset, entry_size, 4 * 1024 * 1024)?;
    if actual_hash != new_hash {
        bail!("写入后的文件校验失败");
    }
    let stored = entry
        .get("integrity")
        .ok_or_else(|| anyhow!("目标条目缺少 ASAR 完整性字段"))?;
    let old_hash = stored
        .get("hash")
        .and_then(Value::as_str)
        .ok_or_else(|| anyhow!("目标条目缺少 integrity.hash"))?
        .to_owned();
    let old_blocks: Vec<String> = stored
        .get("blocks")
        .and_then(Value::as_array)
        .ok_or_else(|| anyhow!("目标条目缺少 integrity.blocks"))?
        .iter()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect();
    if old_blocks.len() != blocks.len() {
        bail!("分块数量发生变化，当前版本不支持非原地重建");
    }
    if let Some(algorithm) = stored.get("algorithm").and_then(Value::as_str) {
        if !algorithm.eq_ignore_ascii_case("SHA256") {
            bail!("不支持的 ASAR 完整性算法：{algorithm}");
        }
    }

    let mut new_header = index.header_json.clone();
    let pairs = std::iter::once((old_hash, actual_hash.clone()))
        .chain(old_blocks.into_iter().zip(blocks.iter().cloned()));
    for (old, new) in pairs {
        if old == new {
            continue;
        }
        if old.len() != 64 || new.len() != 64 {
            bail!("完整性摘要长度不是 SHA-256");
        }
        let old_positions = find_all(&new_header, old.as_bytes());
        if old_positions.len() != 1 {
            bail!("完整性摘要不是头部唯一字段，拒绝模糊替换");
        }
        let pos = old_positions[0];
        new_header[pos..pos + 64].copy_from_slice(new.as_bytes());
    }
    // Validate JSON and the targeted integrity record before committing header bytes.
    let reparsed: Value =
        serde_json::from_slice(&new_header).context("更新后的 ASAR 头部 JSON 无效")?;
    let target_integrity = patch
        .path
        .split('/')
        .try_fold(&reparsed, |node, part| {
            node.get("files").and_then(|f| f.get(part))
        })
        .and_then(|node| node.get("integrity"))
        .ok_or_else(|| anyhow!("更新后的头部缺少目标完整性记录"))?;
    if target_integrity.get("hash").and_then(Value::as_str) != Some(new_hash.as_str()) {
        bail!("更新后的头部完整性摘要校验失败");
    }
    let new_header_hash = sha256_bytes(&new_header);
    if let Some(mutate) = header_mutation {
        mutate(&new_header_hash)?;
    }
    // Bytes 8..16 are the Pickle payload length and string length. The JSON
    // itself starts at byte 16 and is followed by alignment padding.
    file.seek(SeekFrom::Start(16))?;
    file.write_all(&new_header)?;
    file.flush()?;
    file.sync_all()?;
    Ok(AsarPatchResult {
        new_header_hash,
        old_header_hash,
        new_file_hash: new_hash,
        replacements_applied: applied,
        integrity_blocks: blocks.len(),
    })
}

pub fn replace_exe_asar_hash(
    exe_path: &Path,
    old_hash: &str,
    new_hash: &str,
    marker: &str,
) -> Result<bool> {
    if old_hash.len() != 64 || new_hash.len() != 64 {
        bail!("无效的 ASAR 头部摘要长度");
    }
    if !marker.is_ascii() {
        bail!("可执行文件标记必须为 ASCII");
    }
    let mut data = std::fs::read(exe_path)
        .with_context(|| format!("无法读取可执行文件：{}", exe_path.display()))?;
    let positions = find_all(&data, marker.as_bytes());
    if positions.is_empty() {
        return Ok(false);
    }
    if positions.len() > 1 {
        bail!("可执行文件中完整性标记不唯一");
    }
    let start = positions[0] + marker.len();
    let end = start + 64;
    let current = data
        .get(start..end)
        .ok_or_else(|| anyhow!("可执行文件完整性字段被截断"))?;
    if current != old_hash.as_bytes() {
        bail!("可执行文件内嵌的归档摘要与源归档不一致，已拒绝同步");
    }
    data[start..end].copy_from_slice(new_hash.as_bytes());
    let mut file = OpenOptions::new().write(true).open(exe_path)?;
    file.seek(SeekFrom::Start(0))?;
    file.write_all(&data)?;
    file.flush()?;
    file.sync_all()?;
    Ok(true)
}

/// Used by unit tests and future format-specific repair tools.
pub fn build_test_asar(header_json: &[u8], body: &[u8]) -> Vec<u8> {
    let pad = (4 - ((header_json.len() + 4) % 4)) % 4;
    let payload_size = 4 + header_json.len() + pad;
    let pickle_size = 4 + payload_size;
    let mut out = Vec::new();
    out.extend_from_slice(&4_u32.to_le_bytes());
    out.extend_from_slice(&(pickle_size as u32).to_le_bytes());
    out.extend_from_slice(&(payload_size as u32).to_le_bytes());
    out.extend_from_slice(&(header_json.len() as u32).to_le_bytes());
    out.extend_from_slice(header_json);
    out.extend(std::iter::repeat(0_u8).take(pad));
    out.extend_from_slice(body);
    out
}

#[allow(dead_code)]
fn _assert_sha2_available() -> String {
    let mut h = Sha256::new();
    h.update(b"ai-client-zh");
    hex(&h.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Replacement;
    use serde_json::json;
    use std::fs;
    use std::path::PathBuf;

    fn fixture() -> (PathBuf, Vec<u8>, Vec<u8>, FilePatch) {
        let mut original = b"const i18n = cfg.get('enable_i18n', !1); // fixture".to_vec();
        // Cross the 4 MiB ASAR block boundary so the whole-file digest differs
        // from every block digest, as it does in real renderer bundles.
        original.resize(4 * 1024 * 1024 + 37, b'x');
        let mut patched = original.clone();
        let position = patched.windows(2).position(|w| w == b"!1").unwrap() + 1;
        patched[position] = b'0';
        let original_hash = sha256_bytes(&original);
        let patched_hash = sha256_bytes(&patched);
        let block_size = 4 * 1024 * 1024;
        let blocks: Vec<String> = original.chunks(block_size).map(sha256_bytes).collect();
        let header = json!({
            "files": {
                "webview": {
                    "files": {
                        "assets": {
                            "files": {
                                "example.js": {
                                    "size": original.len(),
                                    "offset": "0",
                                    "integrity": {
                                        "algorithm": "SHA256",
                                        "hash": original_hash,
                                        "blockSize": block_size,
                                        "blocks": blocks
                                    }
                                }
                            }
                        }
                    }
                }
            }
        });
        let header_bytes = serde_json::to_vec(&header).unwrap();
        let archive = build_test_asar(&header_bytes, &original);
        let path = std::env::temp_dir().join(format!(
            "ai-zh-asar-{}-{}.asar",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::write(&path, &archive).unwrap();
        let patch = FilePatch {
            path: "webview/assets/example.js".to_owned(),
            original_sha256: original_hash,
            patched_sha256: patched_hash,
            replacements: vec![Replacement {
                find: "!1".to_owned(),
                replace_with: "!0".to_owned(),
                expected_count: 1,
                description: "fixture gate".to_owned(),
            }],
        };
        (path, original, patched, patch)
    }

    #[test]
    fn patches_in_place_and_updates_integrity_metadata() {
        let (path, original, patched, patch) = fixture();
        let before = read_index(&path).unwrap();
        let before_hash = before.header_hash();
        let result = patch_asar_file(&path, &patch, None).unwrap();
        let after = read_index(&path).unwrap();
        assert_ne!(before_hash, result.new_header_hash);
        assert_eq!(after.header_hash(), result.new_header_hash);
        assert_eq!(after.file_size, before.file_size);
        let entry = after.entry(&patch.path).unwrap();
        let content_offset = after.data_offset + node_u64(entry, "offset").unwrap();
        let raw = fs::read(&path).unwrap();
        let content = &raw[content_offset as usize
            ..content_offset as usize + entry["size"].as_u64().unwrap() as usize];
        assert_eq!(content, patched.as_slice());
        assert_ne!(content, original.as_slice());
        assert_eq!(
            entry["integrity"]["hash"].as_str().unwrap(),
            sha256_bytes(&patched)
        );
        assert_eq!(
            entry["integrity"]["blocks"][0].as_str().unwrap(),
            sha256_bytes(&patched[..4 * 1024 * 1024])
        );
        let _ = fs::remove_file(path);
    }

    #[test]
    fn refuses_mismatch_without_modifying_archive() {
        let (path, _original, _patched, mut patch) = fixture();
        patch.replacements[0].expected_count = 2;
        let before = fs::read(&path).unwrap();
        let error = patch_asar_file(&path, &patch, None).unwrap_err();
        assert!(format!("{error:#}").contains("匹配数量不符"));
        assert_eq!(fs::read(&path).unwrap(), before);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn synchronizes_asar_header_hash_in_executable_marker() {
        let path =
            std::env::temp_dir().join(format!("ai-zh-exe-marker-{}.bin", std::process::id()));
        let old = "a".repeat(64);
        let new = "b".repeat(64);
        fs::write(&path, format!("prefixMARK:{old}suffix")).unwrap();
        assert!(replace_exe_asar_hash(&path, &old, &new, "MARK:").unwrap());
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            format!("prefixMARK:{new}suffix")
        );
        let _ = fs::remove_file(path);
    }
}
