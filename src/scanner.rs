use anyhow::{bail, Result};
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

const PATTERNS: &[&str] = &["target", "node_modules", "__pycache__", ".gradle", ".cache"];

#[derive(Debug, Clone)]
pub struct ScanResult {
    pub path: PathBuf,
    pub size: u64,
    pub incomplete: bool,
}

/// Memindai direktori untuk mencari folder target sampah
pub fn scan(root: &Path) -> Result<Vec<ScanResult>> {
    // Tolak jika root adalah symlink
    let metadata = fs::symlink_metadata(root)?;
    if metadata.is_symlink() {
        bail!("path is symlink");
    }

    let mut results = Vec::new();
    let mut walker = WalkDir::new(root).follow_links(false).into_iter();

    while let Some(entry) = walker.next() {
        let entry = match entry {
            Ok(e) => e,
            Err(err) => {
                // Error walk utama di luar target: log warning saja
                eprintln!("Warning: gagal membaca entry: {}", err);
                continue;
            }
        };

        // Lewati symlink sepenuhnya
        if entry.file_type().is_symlink() {
            continue;
        }

        // Hanya proses direktori
        if !entry.file_type().is_dir() {
            continue;
        }

        // Root (depth 0) tidak pernah dicocokkan dengan pola
        if entry.depth() == 0 {
            continue;
        }

        // Cek apakah nama folder cocok dengan pola target
        let file_name = entry.file_name().to_string_lossy();
        if PATTERNS.contains(&file_name.as_ref()) {
            let target_path = entry.path().to_path_buf();

            // Walk terpisah untuk hitung ukuran folder target
            let (size, incomplete) = scan_target_folder(&target_path);

            results.push(ScanResult {
                path: target_path,
                size,
                incomplete,
            });

            // Skip traversing ke dalam folder target di walk utama
            walker.skip_current_dir();
        }
    }

    // Urutkan hasil descending berdasarkan size
    results.sort_by_key(|a| std::cmp::Reverse(a.size));

    Ok(results)
}

/// Menghitung total ukuran file di dalam folder target dengan walk terpisah
fn scan_target_folder(path: &Path) -> (u64, bool) {
    let mut total_size = 0u64;
    let mut incomplete = false;

    for entry in WalkDir::new(path).follow_links(false) {
        match entry {
            Ok(e) => {
                // Lewati symlink
                if e.file_type().is_symlink() {
                    continue;
                }

                // Hanya hitung ukuran file
                if e.file_type().is_file() {
                    match e.metadata() {
                        Ok(meta) => total_size += meta.len(),
                        Err(err) => {
                            eprintln!("Warning: gagal membaca metadata {}: {}", e.path().display(), err);
                            incomplete = true;
                        }
                    }
                }
            }
            Err(err) => {
                eprintln!("Warning: gagal membaca entry di {}: {}", path.display(), err);
                incomplete = true;
            }
        }
    }

    (total_size, incomplete)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, File};
    use std::io::Write;
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;
    use tempfile::TempDir;

    #[test]
    fn test_scanner_with_multiple_targets() -> Result<()> {
        let temp_dir = TempDir::new()?;
        let temp_path = temp_dir.path();

        // Buat target/ dengan 200 B
        let target_dir = temp_path.join("target");
        fs::create_dir(&target_dir)?;
        let mut file1 = File::create(target_dir.join("build.o"))?;
        file1.write_all(&vec![0u8; 200])?;

        // Buat subfolder blocked/ dengan permission 0
        let blocked_dir = target_dir.join("blocked");
        fs::create_dir(&blocked_dir)?;

        // Cek apakah running sebagai root
        let uid_output = Command::new("id").arg("-u").output()?;
        let uid = String::from_utf8_lossy(&uid_output.stdout).trim().to_string();

        if uid == "0" {
            println!("Running as root (uid=0), skipping permission test");
            // Kembalikan permission ke 0755
            fs::set_permissions(&blocked_dir, fs::Permissions::from_mode(0o755))?;
        } else {
            // Set permission ke 0 untuk non-root
            fs::set_permissions(&blocked_dir, fs::Permissions::from_mode(0o000))?;
        }

        // Buat node_modules/ dengan 500 B
        let node_modules_dir = temp_path.join("node_modules");
        fs::create_dir(&node_modules_dir)?;
        let mut file2 = File::create(node_modules_dir.join("package.js"))?;
        file2.write_all(&vec![0u8; 500])?;

        // Buat symlink target_symlink -> target/
        #[cfg(unix)]
        std::os::unix::fs::symlink(&target_dir, temp_path.join("target_symlink"))?;

        // Scan
        let results = scan(temp_path)?;

        // Kembalikan permission blocked/ ke 0755 sebelum TempDir dihapus
        if uid != "0" {
            fs::set_permissions(&blocked_dir, fs::Permissions::from_mode(0o755))?;
        }

        // Verifikasi
        assert_eq!(results.len(), 2, "Harus ada 2 target folder");

        // Verifikasi urutan: node_modules (500 B) sebelum target (200 B)
        assert_eq!(results[0].path.file_name().unwrap(), "node_modules");
        assert_eq!(results[0].size, 500);
        assert_eq!(results[0].incomplete, false);

        assert_eq!(results[1].path.file_name().unwrap(), "target");
        assert_eq!(results[1].size, 200);

        if uid == "0" {
            println!("Root user: incomplete flag not tested");
        } else {
            assert_eq!(results[1].incomplete, true, "Target harus incomplete karena blocked/");
        }

        // Verifikasi symlink tidak dicatat
        assert!(results.iter().all(|r| r.path.file_name().unwrap() != "target_symlink"));

        Ok(())
    }

    #[test]
    fn test_symlink_root_rejected() -> Result<()> {
        let temp_dir = TempDir::new()?;
        let real_path = temp_dir.path().join("real");
        fs::create_dir(&real_path)?;

        let symlink_path = temp_dir.path().join("link");
        #[cfg(unix)]
        std::os::unix::fs::symlink(&real_path, &symlink_path)?;

        // Scan dengan symlink root harus error
        let result = scan(&symlink_path);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("symlink"));

        Ok(())
    }
}
