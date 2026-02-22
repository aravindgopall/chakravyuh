use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Read},
    path::{Path, PathBuf},
};
use walkdir::WalkDir;

pub const STORE_DIR: &str = ".chakravyuh";

pub fn is_store_path(p: &Path) -> bool {
    // exclude ".chakravyuh" at root
    p.components()
        .next()
        .map(|c| c.as_os_str() == STORE_DIR)
        .unwrap_or(false)
}

pub fn list_files_rel(root: &Path) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    for entry in WalkDir::new(root).follow_links(false) {
        let entry = entry?;
        let p = entry.path();

        if p == root {
            continue;
        }

        let rel = p.strip_prefix(root).unwrap().to_path_buf();
        if is_store_path(&rel) {
            // skip store
            if entry.file_type().is_dir() {
                // WalkDir will still descend unless we skip; simplest: just ignore entries,
                // but it will keep descending. That's OK for MVP; store is small.
            }
            continue;
        }

        if entry.file_type().is_file() {
            out.push(rel);
        }
    }
    out.sort();
    Ok(out)
}

pub fn read_file_bytes(root: &Path, rel: &Path) -> Result<Vec<u8>> {
    let p = root.join(rel);
    let mut f = fs::File::open(&p)
        .with_context(|| format!("failed to open file {}", rel.display()))?;
    let mut buf = Vec::new();
    f.read_to_end(&mut buf)?;
    Ok(buf)
}

pub fn sha256_bytes(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    hex::encode(h.finalize())
}

pub fn ensure_parent_dir(root: &Path, rel: &Path) -> Result<()> {
    if let Some(parent) = rel.parent() {
        fs::create_dir_all(root.join(parent))?;
    }
    Ok(())
}

/// Simple "safe backup" before destructive operations (checkout).
pub fn backup_existing_file(root: &Path, rel: &Path, backup_dir: &Path) -> Result<()> {
    let src = root.join(rel);
    if !src.exists() {
        return Ok(());
    }
    let dst = backup_dir.join(rel);
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::rename(&src, &dst).or_else(|_| {
        // fallback to copy+remove for cross-device cases
        fs::copy(&src, &dst)?;
        fs::remove_file(&src)?;
        Ok::<(), anyhow::Error>(())
    })?;
    Ok(())
}