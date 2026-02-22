use crate::fs;
use anyhow::{Context, Result};
use std::{
    collections::HashSet,
    fs as stdfs,
    path::{Path, PathBuf},
};

/// Simple content-addressed storage.
/// Blob path: objects/aa/bb/<hash>
pub struct Cas {
    root: PathBuf,
}

impl Cas {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn init(&self) -> Result<()> {
        stdfs::create_dir_all(&self.root)?;
        Ok(())
    }

    pub fn put(&self, bytes: &[u8]) -> Result<String> {
        let hash = fs::sha256_bytes(bytes);
        let (d1, d2) = (&hash[0..2], &hash[2..4]);
        let dir = self.root.join(d1).join(d2);
        stdfs::create_dir_all(&dir)?;
        let path = dir.join(&hash);

        if !path.exists() {
            stdfs::write(&path, bytes)
                .with_context(|| format!("failed to write blob {}", &hash))?;
        }
        Ok(hash)
    }

    pub fn get(&self, hash: &str) -> Result<Vec<u8>> {
        let path = self.path_for(hash);
        let bytes = stdfs::read(&path)
            .with_context(|| format!("failed to read blob {} at {}", hash, path.display()))?;
        Ok(bytes)
    }

    pub fn path_for(&self, hash: &str) -> PathBuf {
        let (d1, d2) = (&hash[0..2], &hash[2..4]);
        self.root.join(d1).join(d2).join(hash)
    }

    pub fn gc(&self, keep: &HashSet<String>) -> Result<usize> {
        let mut removed = 0usize;
        if !self.root.exists() {
            return Ok(0);
        }

        for d1 in stdfs::read_dir(&self.root)? {
            let d1 = d1?;
            if !d1.file_type()?.is_dir() { continue; }
            for d2 in stdfs::read_dir(d1.path())? {
                let d2 = d2?;
                if !d2.file_type()?.is_dir() { continue; }
                for f in stdfs::read_dir(d2.path())? {
                    let f = f?;
                    if !f.file_type()?.is_file() { continue; }
                    let name = f.file_name().to_string_lossy().to_string();
                    if !keep.contains(&name) {
                        let _ = stdfs::remove_file(f.path());
                        removed += 1;
                    }
                }
            }
        }

        // optional: cleanup empty dirs (best-effort)
        cleanup_empty_dirs(&self.root)?;
        Ok(removed)
    }
}

fn cleanup_empty_dirs(root: &Path) -> Result<()> {
    // best-effort: depth-first remove empties
    let mut dirs: Vec<PathBuf> = Vec::new();
    for e in walkdir::WalkDir::new(root) {
        let e = e?;
        if e.file_type().is_dir() {
            dirs.push(e.path().to_path_buf());
        }
    }
    dirs.sort_by_key(|p| std::cmp::Reverse(p.components().count()));
    for d in dirs {
        let _ = stdfs::remove_dir(&d);
    }
    Ok(())
}