use anyhow::Result;
use std::fs;
use std::path::{Path, PathBuf};

use crate::scanner::ScanResult;

#[derive(Debug, Clone)]
pub struct CleanupReport {
    pub deleted_count: usize,
    pub freed_space: u64,
    pub failed_items: Vec<(PathBuf, String)>,
}

/// Menghapus item yang dipilih dengan validasi keamanan
pub fn execute(items: &[ScanResult], target: &Path) -> Result<CleanupReport> {
    let mut deleted_count = 0usize;
    let mut freed_space = 0u64;
    let mut failed_items = Vec::new();

    // Canonicalize target sekali di awal
    let canon_target = match target.canonicalize() {
        Ok(p) => p,
        Err(e) => {
            return Err(anyhow::anyhow!("Gagal canonicalize target: {}", e));
        }
    };

    for item in items {
        // Cek metadata symlink dulu
        let sym_meta = match fs::symlink_metadata(&item.path) {
            Ok(m) => m,
            Err(e) => {
                let reason = if e.kind() == std::io::ErrorKind::NotFound {
                    "item_not_found"
                } else {
                    "io_error"
                };
                failed_items.push((item.path.clone(), reason.to_string()));
                continue;
            }
        };

        // Jika symlink, tolak
        if sym_meta.is_symlink() {
            failed_items.push((item.path.clone(), "outside_target_path".to_string()));
            continue;
        }

        // Canonicalize item
        let canon_item = match item.path.canonicalize() {
            Ok(p) => p,
            Err(e) => {
                let reason = if e.kind() == std::io::ErrorKind::NotFound {
                    "item_not_found"
                } else {
                    "io_error"
                };
                failed_items.push((item.path.clone(), reason.to_string()));
                continue;
            }
        };

        // Validasi: harus dalam target dan tidak sama dengan target
        if !canon_item.starts_with(&canon_target) || canon_item == canon_target {
            failed_items.push((item.path.clone(), "outside_target_path".to_string()));
            continue;
        }

        // Hapus
        let remove_result = if sym_meta.is_dir() {
            fs::remove_dir_all(&item.path)
        } else {
            fs::remove_file(&item.path)
        };

        match remove_result {
            Ok(()) => {
                deleted_count += 1;
                freed_space += item.size;
            }
            Err(e) => {
                let reason = if e.kind() == std::io::ErrorKind::PermissionDenied {
                    "permission_denied"
                } else {
                    "io_error"
                };
                failed_items.push((item.path.clone(), reason.to_string()));
            }
        }
    }

    Ok(CleanupReport {
        deleted_count,
        freed_space,
        failed_items,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, File};
    use std::io::Write;
    use tempfile::TempDir;

    #[test]
    fn test_sibling_outside_target() -> Result<()> {
        let temp = TempDir::new()?;
        let root = temp.path();

        let target = root.join("target_dir");
        fs::create_dir(&target)?;

        let sibling = root.join("sibling");
        fs::create_dir(&sibling)?;
        let mut f = File::create(sibling.join("file.txt"))?;
        f.write_all(b"data")?;

        let items = vec![ScanResult {
            path: sibling.clone(),
            size: 100,
            incomplete: false,
            last_modified: None,
        }];

        let report = execute(&items, &target)?;

        assert_eq!(report.deleted_count, 0);
        assert_eq!(report.freed_space, 0);
        assert_eq!(report.failed_items.len(), 1);
        assert_eq!(report.failed_items[0].0, sibling);
        assert_eq!(report.failed_items[0].1, "outside_target_path");
        assert!(sibling.exists(), "Sibling harus tetap ada");

        Ok(())
    }

    #[test]
    fn test_sibling_with_similar_prefix() -> Result<()> {
        let temp = TempDir::new()?;
        let root = temp.path();

        let target = root.join("target_dir");
        fs::create_dir(&target)?;

        let sibling_prefix = root.join("target_dir_backup");
        fs::create_dir(&sibling_prefix)?;
        let mut f = File::create(sibling_prefix.join("file.txt"))?;
        f.write_all(b"backup")?;

        let items = vec![ScanResult {
            path: sibling_prefix.clone(),
            size: 200,
            incomplete: false,
            last_modified: None,
        }];

        let report = execute(&items, &target)?;

        assert_eq!(report.deleted_count, 0);
        assert_eq!(report.freed_space, 0);
        assert_eq!(report.failed_items.len(), 1);
        assert_eq!(report.failed_items[0].1, "outside_target_path");
        assert!(sibling_prefix.exists(), "Sibling dengan prefix sama harus tetap ada");

        Ok(())
    }

    #[test]
    fn test_item_same_as_target() -> Result<()> {
        let temp = TempDir::new()?;
        let target = temp.path().join("target_dir");
        fs::create_dir(&target)?;

        let items = vec![ScanResult {
            path: target.clone(),
            size: 0,
            incomplete: false,
            last_modified: None,
        }];

        let report = execute(&items, &target)?;

        assert_eq!(report.deleted_count, 0);
        assert_eq!(report.freed_space, 0);
        assert_eq!(report.failed_items.len(), 1);
        assert_eq!(report.failed_items[0].1, "outside_target_path");
        assert!(target.exists(), "Target tidak boleh dihapus");

        Ok(())
    }

    #[test]
    fn test_selective_deletion() -> Result<()> {
        let temp = TempDir::new()?;
        let target = temp.path().join("target_dir");
        fs::create_dir(&target)?;

        let sub = target.join("sub");
        fs::create_dir(&sub)?;
        let mut f1 = File::create(sub.join("file1.txt"))?;
        f1.write_all(&vec![0u8; 100])?;

        let keep = target.join("keep");
        fs::create_dir(&keep)?;
        let mut f2 = File::create(keep.join("file2.txt"))?;
        f2.write_all(&vec![0u8; 50])?;

        let items = vec![ScanResult {
            path: sub.clone(),
            size: 100,
            incomplete: false,
            last_modified: None,
        }];

        let report = execute(&items, &target)?;

        assert_eq!(report.deleted_count, 1);
        assert_eq!(report.freed_space, 100);
        assert_eq!(report.failed_items.len(), 0);
        assert!(!sub.exists(), "Sub harus terhapus");
        assert!(keep.exists(), "Keep harus tetap ada");

        Ok(())
    }

    #[test]
    fn test_empty_items() -> Result<()> {
        let temp = TempDir::new()?;
        let target = temp.path().join("target_dir");
        fs::create_dir(&target)?;

        let items = vec![];
        let report = execute(&items, &target)?;

        assert_eq!(report.deleted_count, 0);
        assert_eq!(report.freed_space, 0);
        assert_eq!(report.failed_items.len(), 0);

        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn test_symlink_inside_target() -> Result<()> {
        let temp = TempDir::new()?;
        let root = temp.path();

        let target = root.join("target_dir");
        fs::create_dir(&target)?;

        let real_file = root.join("real_file.txt");
        let mut f = File::create(&real_file)?;
        f.write_all(b"real data")?;

        let symlink = target.join("link_to_real");
        std::os::unix::fs::symlink(&real_file, &symlink)?;

        let items = vec![ScanResult {
            path: symlink.clone(),
            size: 50,
            incomplete: false,
            last_modified: None,
        }];

        let report = execute(&items, &target)?;

        assert_eq!(report.deleted_count, 0);
        assert_eq!(report.freed_space, 0);
        assert_eq!(report.failed_items.len(), 1);
        assert_eq!(report.failed_items[0].1, "outside_target_path");
        assert!(symlink.exists(), "Symlink tidak boleh dihapus");
        assert!(real_file.exists(), "Target symlink harus tetap ada");

        Ok(())
    }
}
