use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use tracing::{debug, info};

#[derive(Debug, Clone)]
pub struct CasStore {
    base_path: PathBuf,
    max_blob_size: u64,
}

#[derive(Debug, thiserror::Error)]
pub enum CasError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("blob too large: {size} bytes (max {max} bytes)")]
    BlobTooLarge { size: u64, max: u64 },
    #[error("hash mismatch: expected {expected}, got {actual}")]
    HashMismatch { expected: String, actual: String },
    #[error("blob not found: {0}")]
    NotFound(String),
}

impl CasStore {
    pub fn new(base_path: impl Into<PathBuf>, max_blob_size: u64) -> Self {
        Self {
            base_path: base_path.into(),
            max_blob_size,
        }
    }

    /// Put a blob into the CAS. Returns the content hash.
    /// Dedup: if hash already exists, the file is not written again.
    pub fn put(&self, data: &[u8]) -> Result<String, CasError> {
        if data.len() as u64 > self.max_blob_size {
            return Err(CasError::BlobTooLarge {
                size: data.len() as u64,
                max: self.max_blob_size,
            });
        }

        let hash = Self::hash(data);
        let path = self.blob_path(&hash);

        if path.exists() {
            debug!(hash = %hash, "blob already exists (dedup)");
            return Ok(hash);
        }

        // Ensure parent directory exists
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        // Write to temp file first, then rename for atomicity
        let tmp_path = path.with_extension("tmp");
        std::fs::write(&tmp_path, data)?;
        std::fs::rename(&tmp_path, &path)?;

        info!(hash = %hash, size = data.len(), "stored blob in CAS");
        Ok(hash)
    }

    /// Get a blob from the CAS by its hash.
    pub fn get(&self, hash: &str) -> Result<Vec<u8>, CasError> {
        let path = self.blob_path(hash);
        let data = std::fs::read(&path)?;

        // Verify integrity
        let actual = Self::hash(&data);
        if actual != hash {
            return Err(CasError::HashMismatch {
                expected: hash.to_string(),
                actual,
            });
        }

        debug!(hash = %hash, size = data.len(), "retrieved blob from CAS");
        Ok(data)
    }

    /// Check if a blob exists in the CAS.
    pub fn exists(&self, hash: &str) -> bool {
        self.blob_path(hash).exists()
    }

    /// Remove a blob from the CAS.
    pub fn remove(&self, hash: &str) -> Result<(), CasError> {
        let path = self.blob_path(hash);
        if path.exists() {
            std::fs::remove_file(&path)?;
            debug!(hash = %hash, "removed blob from CAS");
        }
        Ok(())
    }

    /// Return all content hashes currently in the CAS.
    /// Walks the directory tree and returns the relative hash paths.
    pub fn list_hashes(&self) -> Result<Vec<String>, CasError> {
        let mut hashes = Vec::new();
        self.walk_dir(&self.base_path, &mut hashes)?;
        Ok(hashes)
    }

    fn walk_dir(&self, dir: &Path, hashes: &mut Vec<String>) -> Result<(), CasError> {
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                self.walk_dir(&path, hashes)?;
            } else {
                let rel = match path.strip_prefix(&self.base_path) {
                    Ok(p) => p,
                    Err(_) => &path,
                };
                let hash = rel.to_string_lossy().replace('/', "");
                hashes.push(hash);
            }
        }
        Ok(())
    }

    /// CAS cleanup: given a set of hashes that are still referenced,
    /// remove any blobs not in the set.
    pub fn gc(&self, referenced: &std::collections::HashSet<String>) -> Result<GcResult, CasError> {
        let all = self.list_hashes()?;
        let mut removed = 0u64;
        let mut kept = 0u64;

        for hash in &all {
            if referenced.contains(hash) {
                kept += 1;
            } else {
                self.remove(hash)?;
                removed += 1;
                debug!(hash = %hash, "removed unreferenced blob");
            }
        }

        info!(removed, kept, "CAS garbage collection complete");
        Ok(GcResult { removed, kept })
    }

    /// SHA-256 hash of data, returned as lowercase hex.
    pub fn hash(data: &[u8]) -> String {
        let mut hasher = Sha256::new();
        hasher.update(data);
        hex::encode(hasher.finalize())
    }

    /// Convert a content hash to a filesystem path.
    /// Uses first 2 chars as directory prefix for sharding:
    /// e.g. "ab1234..." → "ab/1234..."
    fn blob_path(&self, hash: &str) -> PathBuf {
        let (prefix, rest) = hash.split_at(2.min(hash.len()));
        self.base_path.join(prefix).join(rest)
    }
}

#[derive(Debug, Default)]
pub struct GcResult {
    pub removed: u64,
    pub kept: u64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn test_put_get_dedup() -> Result<(), Box<dyn std::error::Error>> {
        let dir = tempfile::tempdir()?;
        let store = CasStore::new(dir.path().to_str().ok_or("no str")?, 1024 * 1024);

        let data = b"hello world";
        let h1 = store.put(data)?;
        let h2 = store.put(data)?;
        assert_eq!(h1, h2);

        let got = store.get(&h1)?;
        assert_eq!(got, data);
        Ok(())
    }

    #[test]
    fn test_blob_too_large() -> Result<(), Box<dyn std::error::Error>> {
        let dir = tempfile::tempdir()?;
        let store = CasStore::new(dir.path().to_str().ok_or("no str")?, 10);

        let data = b"this is definitely more than 10 bytes";
        assert!(matches!(store.put(data), Err(CasError::BlobTooLarge { .. })));
        Ok(())
    }

    #[test]
    fn test_gc_removes_orphans() -> Result<(), Box<dyn std::error::Error>> {
        let dir = tempfile::tempdir()?;
        let store = CasStore::new(dir.path().to_str().ok_or("no str")?, 1024 * 1024);

        let h1 = store.put(b"keep me")?;
        let h2 = store.put(b"remove me")?;

        let mut referenced = HashSet::new();
        referenced.insert(h1.clone());

        let result = store.gc(&referenced)?;
        assert_eq!(result.removed, 1);
        assert_eq!(result.kept, 1);
        assert!(store.exists(&h1));
        assert!(!store.exists(&h2));
        Ok(())
    }
}
