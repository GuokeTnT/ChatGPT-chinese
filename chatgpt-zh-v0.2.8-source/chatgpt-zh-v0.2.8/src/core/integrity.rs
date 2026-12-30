use anyhow::{anyhow, Context, Result};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use crate::util::{hex, sha256_bytes};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileIntegrity {
    pub algorithm: String,
    pub hash: String,
    pub block_size: usize,
    pub blocks: Vec<String>,
}

pub fn hash_file_blocks(
    file: &mut File,
    offset: u64,
    size: u64,
    block_size: usize,
) -> Result<(String, Vec<String>)> {
    if block_size == 0 {
        return Err(anyhow!("ASAR 分块大小不能为 0"));
    }
    file.seek(SeekFrom::Start(offset))?;
    let mut whole = Sha256::new();
    let mut blocks = Vec::new();
    let mut left = size;
    let mut buf = vec![0_u8; block_size.min(4 * 1024 * 1024)];
    let mut block_hasher = Sha256::new();
    let mut in_block = 0_usize;
    while left > 0 {
        let want = (buf.len() as u64)
            .min(left)
            .min((block_size - in_block) as u64) as usize;
        file.read_exact(&mut buf[..want])?;
        whole.update(&buf[..want]);
        block_hasher.update(&buf[..want]);
        in_block += want;
        left -= want as u64;
        if in_block == block_size {
            blocks.push(hex(&block_hasher.finalize_reset()));
            in_block = 0;
        }
    }
    if in_block > 0 || size == 0 {
        blocks.push(hex(&block_hasher.finalize_reset()));
    }
    Ok((hex(&whole.finalize()), blocks))
}

pub fn verify_file_blocks(path: &Path, size: u64, expected: &FileIntegrity) -> Result<bool> {
    let mut file = File::open(path)?;
    if expected.algorithm.eq_ignore_ascii_case("SHA256") {
        let (hash, blocks) = hash_file_blocks(&mut file, 0, size, expected.block_size)?;
        return Ok(hash == expected.hash && blocks == expected.blocks);
    }
    Err(anyhow!("不支持的完整性算法：{}", expected.algorithm))
}

pub fn sha256_reader(file: &mut File, size: u64) -> Result<String> {
    file.seek(SeekFrom::Start(0))?;
    let mut left = size;
    let mut hasher = Sha256::new();
    let mut buf = vec![0_u8; 1024 * 1024];
    while left > 0 {
        let want = (buf.len() as u64).min(left) as usize;
        file.read_exact(&mut buf[..want])
            .with_context(|| "读取归档时提前到达文件末尾")?;
        hasher.update(&buf[..want]);
        left -= want as u64;
    }
    Ok(hex(&hasher.finalize()))
}

pub fn verify_sha256(bytes: &[u8], expected: &str) -> bool {
    sha256_bytes(bytes).eq_ignore_ascii_case(expected)
}
