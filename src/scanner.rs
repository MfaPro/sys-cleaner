use anyhow::{bail, Result};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use walkdir::WalkDir;

const PATTERNS: &[&str] = &["target", "node_modules", "__pycache__", ".gradle", ".cache"];

#[derive(Debug, Clone)]
pub struct ScanResult {
    pub path: PathBuf,
    pub size: u64,
    pub incomplete: bool,
    pub last_modified: Option<SystemTime>,
}

pub struct ScanOutput {
    pub results: Vec<ScanResult>,
    pub ignored_count: usize,
}

/// Memindai direktori untuk mencari folder target sampah
pub fn scan(root: &Path, days: Option<u64>, config: &crate::config::Config) -> Result<ScanOutput> {
    // Tolak jika root adalah symlink
    let metadata = fs::symlink_metadata(root)?;
    if metadata.is_symlink() {
        bail!("path is symlink");
    }

    let root_canon = root.canonicalize()?;

    let root = root_canon.as_path();
    let mut results = Vec::new();
    let mut ignored_count = 0usize;
    let mut walker = WalkDir::new(root).follow_links(false).into_iter();

    let checker = crate::config::WhitelistChecker::new(root, &config.whitelist)
        .map_err(|e| anyhow::anyhow!(e))?;

    let mut target_names: Vec<String> = PATTERNS.iter().map(|s| s.to_string()).collect();
    target_names.extend(config.custom_targets.iter().cloned());

    while let Some(entry) = walker.next() {
        let entry = match entry {
            Ok(e) => e,
            Err(err) => {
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

        // Lewati direktori yang ada di whitelist
        if checker.is_whitelisted(entry.path()) {
            walker.skip_current_dir();
            continue;
        }

        // Cek apakah nama folder cocok dengan pola target
        let file_name = entry.file_name().to_string_lossy();
        if target_names.iter().any(|n| n == file_name.as_ref()) {
            let target_path = entry.path().to_path_buf();

            // Walk tambahan untuk hitung ukuran, incomplete, dan mtime terbaru
            let (size, incomplete, last_modified) = scan_target_folder(&target_path);

            // Filter --days
            if let Some(n) = days {
                if let Some(mtime) = last_modified {
                    if umur_hari(mtime) <= n {
                        ignored_count += 1;
                        walker.skip_current_dir();
                        continue;
                    }
                } else {
                    // Target kosong (last_modified = None), diabaikan saat --days aktif
                    ignored_count += 1;
                    walker.skip_current_dir();
                    continue;
                }
            }

            results.push(ScanResult {
                path: target_path,
                size,
                incomplete,
                last_modified,
            });

            // Skip traversing ke dalam folder target di walk utama
            walker.skip_current_dir();
        }
    }

    // Urutkan hasil descending berdasarkan size
    results.sort_by_key(|a| std::cmp::Reverse(a.size));

    Ok(ScanOutput {
        results,
        ignored_count,
    })
}

/// Menghitung total ukuran file, incomplete, dan mtime terbaru di dalam folder target
fn scan_target_folder(path: &Path) -> (u64, bool, Option<SystemTime>) {
    let mut total_size = 0u64;
    let mut incomplete = false;
    let mut newest_mtime: Option<SystemTime> = None;

    for entry in WalkDir::new(path).follow_links(false) {
        match entry {
            Ok(e) => {
                // Lewati symlink
                if e.file_type().is_symlink() {
                    continue;
                }

                if e.file_type().is_file() {
                    match e.metadata() {
                        Ok(meta) => {
                            total_size += meta.len();

                            if let Ok(mtime) = meta.modified() {
                                newest_mtime = match newest_mtime {
                                    Some(prev) if prev > mtime => Some(prev),
                                    _ => Some(mtime),
                                };
                            }
                        }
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

    (total_size, incomplete, newest_mtime)
}

/// Hitung selisih hari antara mtime dan waktu sekarang (dibulatkan ke bawah)
fn umur_hari(mtime: SystemTime) -> u64 {
    let now = SystemTime::now();
    let durasi = now.duration_since(mtime).unwrap_or(Duration::from_secs(0));
    durasi.as_secs() / 86400
}

/// Format ukuran byte menjadi string terbaca
pub fn format_size(size: u64) -> String {
    humansize::format_size(size, humansize::BINARY)
}

/// Cetak ringkasan hasil pemindaian
pub fn print_summary(output: &ScanOutput, dry_run: bool) {
    let total_size: u64 = output.results.iter().map(|r| r.size).sum();

    println!("Pemindaian selesai");
    println!("==================");
    println!("Jumlah target: {}", output.results.len());
    println!("Total ukuran: {}", format_size(total_size));
    println!("Diabaikan: {}", output.ignored_count);
    println!("Daftar target:");
    for (i, r) in output.results.iter().enumerate() {
        let incomplete_tag = if r.incomplete { " (incomplete)" } else { "" };
        let age_tag = match r.last_modified {
            Some(mtime) => format!(" (umur {} hari)", umur_hari(mtime)),
            None => " (tidak ada file)".to_string(),
        };
        println!("  {}. {}    {}{}{}", i + 1, r.path.display(), format_size(r.size), incomplete_tag, age_tag);
    }
    if dry_run {
        println!("\n[Mode --dry-run: tidak ada file yang dihapus.]");
    }
}

#[cfg(test)]
mod tests {
    use crate::config::Config;
    use super::*;
    use std::fs::{self, File};
    use std::io::Write;
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;
    #[cfg(unix)]
    use std::process::Command;
    use tempfile::TempDir;

    #[cfg(unix)]
    #[test]
    fn test_scanner_with_multiple_targets() -> Result<()> {
        let temp_dir = TempDir::new()?;
        let temp_path = temp_dir.path();

        let target_dir = temp_path.join("target");
        fs::create_dir(&target_dir)?;
        let mut file1 = File::create(target_dir.join("build.o"))?;
        file1.write_all(&vec![0u8; 200])?;

        let blocked_dir = target_dir.join("blocked");
        fs::create_dir(&blocked_dir)?;

        let uid_output = Command::new("id").arg("-u").output()?;
        let uid = String::from_utf8_lossy(&uid_output.stdout).trim().to_string();

        if uid == "0" {
            println!("Running as root (uid=0), skipping permission test");
            fs::set_permissions(&blocked_dir, fs::Permissions::from_mode(0o755))?;
        } else {
            fs::set_permissions(&blocked_dir, fs::Permissions::from_mode(0o000))?;
        }

        let node_modules_dir = temp_path.join("node_modules");
        fs::create_dir(&node_modules_dir)?;
        let mut file2 = File::create(node_modules_dir.join("package.js"))?;
        file2.write_all(&vec![0u8; 500])?;

        #[cfg(unix)]
        std::os::unix::fs::symlink(&target_dir, temp_path.join("target_symlink"))?;

        let output = scan(temp_path, None, &Config::default())?;

        if uid != "0" {
            fs::set_permissions(&blocked_dir, fs::Permissions::from_mode(0o755))?;
        }

        assert_eq!(output.results.len(), 2);
        assert_eq!(output.results[0].path.file_name().unwrap(), "node_modules");
        assert_eq!(output.results[0].size, 500);
        assert!(!output.results[0].incomplete);

        assert_eq!(output.results[1].path.file_name().unwrap(), "target");
        assert_eq!(output.results[1].size, 200);

        if uid != "0" {
            assert!(output.results[1].incomplete);
        }

        assert!(output.results.iter().all(|r| r.path.file_name().unwrap() != "target_symlink"));

        Ok(())
    }

    #[test]
    fn test_scanner_with_days_filter() -> Result<()> {
        let temp_dir = TempDir::new()?;
        let temp_path_canon = temp_dir.path().canonicalize()?;
        let temp_path = temp_path_canon.as_path();

        let old_target = temp_path.join("old").join("target");
        fs::create_dir_all(&old_target)?;
        {
            let mut f = File::create(old_target.join("old_file.txt"))?;
            f.write_all(&vec![0u8; 100])?;
            let mtime = SystemTime::now() - Duration::from_secs(1000 * 86400);
            f.set_modified(mtime)?;
        }

        let new_target = temp_path.join("new").join("target");
        fs::create_dir_all(&new_target)?;
        {
            let mut f = File::create(new_target.join("new_file.txt"))?;
            f.write_all(&vec![0u8; 100])?;
        }

        let output = scan(temp_path, Some(7), &Config::default())?;

        assert_eq!(output.results.len(), 1);
        assert_eq!(output.ignored_count, 1);
        assert_eq!(output.results[0].path, old_target);

        Ok(())
    }

    #[test]
    fn test_scanner_without_days() -> Result<()> {
        let temp_dir = TempDir::new()?;
        let temp_path = temp_dir.path();

        let old_target = temp_path.join("old").join("target");
        fs::create_dir_all(&old_target)?;
        File::create(old_target.join("file.txt"))?;

        let new_target = temp_path.join("new").join("target");
        fs::create_dir_all(&new_target)?;
        File::create(new_target.join("file.txt"))?;

        let output = scan(temp_path, None, &Config::default())?;

        assert_eq!(output.results.len(), 2);
        assert_eq!(output.ignored_count, 0);

        Ok(())
    }

    #[test]
    fn test_scan_does_not_delete_files() -> Result<()> {
        let temp_dir = TempDir::new()?;
        let temp_path = temp_dir.path();

        let target_dir = temp_path.join("target");
        fs::create_dir(&target_dir)?;
        File::create(target_dir.join("file1.txt"))?;
        File::create(temp_dir.path().join("file2.txt"))?;

        let sebelum = hitung_file(temp_path)?;
        let output = scan(temp_path, None, &Config::default())?;
        print_summary(&output, true);
        let sesudah = hitung_file(temp_path)?;

        assert_eq!(sebelum, sesudah, "File tidak boleh dihapus saat scan");

        Ok(())
    }

    fn hitung_file(dir: &Path) -> Result<usize> {
        let mut count = 0;
        for entry in WalkDir::new(dir).follow_links(false) {
            if let Ok(e) = entry {
                if e.file_type().is_file() {
                    count += 1;
                }
            }
        }
        Ok(count)
    }

    #[test]
    fn test_scan_skips_whitelisted_nested_folder() -> Result<()> {
        let temp_dir = TempDir::new()?;
        let temp_path_canon = temp_dir.path().canonicalize()?;
        let temp_path = temp_path_canon.as_path();

        // Buat backup/critical/file.txt
        let backup_critical = temp_path.join("backup").join("critical");
        fs::create_dir_all(&backup_critical)?;
        File::create(backup_critical.join("file.txt"))?;

        // Buat backup/other.txt
        let backup_dir = temp_path.join("backup");
        fs::create_dir_all(&backup_dir)?;
        File::create(backup_dir.join("other.txt"))?;

        // Buat target/build.o
        let target_dir = temp_path.join("target");
        fs::create_dir(&target_dir)?;
        File::create(target_dir.join("build.o"))?;

        // Config dengan whitelist
        let mut config = Config::default();
        config.whitelist = vec!["backup/critical".to_string()];
        config.custom_targets = vec![];

        let output = scan(temp_path, None, &config)?;

        // Assert: tidak ada entry di results.path yang berada di dalam backup/critical
        for result in &output.results {
            assert!(!result.path.starts_with(&backup_critical),
                "backup/critical seharusnya di-skip oleh whitelist");
        }

        // Assert: results berisi tepat satu entry, yaitu target/
        // ignored_count = 0 karena tidak ada --days filter
        assert_eq!(output.results.len(), 1);
        assert_eq!(output.results[0].path.file_name().unwrap(), "target");
        assert_eq!(output.ignored_count, 0);

        Ok(())
    }

    #[test]
    fn test_scan_detects_custom_target() -> Result<()> {
        let temp_dir = TempDir::new()?;
        let temp_path = temp_dir.path();

        let dist_dir = temp_path.join("dist");
        fs::create_dir(&dist_dir)?;
        let mut f = File::create(dist_dir.join("app.bin"))?;
        f.write_all(b"x")?;

        let config = Config {
            whitelist: vec![],
            custom_targets: vec!["dist".to_string()],
        };

        let output = scan(temp_path, None, &config)?;

        assert_eq!(output.results.len(), 1);
        assert_eq!(output.results[0].path.file_name().unwrap(), "dist");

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

        let result = scan(&symlink_path, None, &Config::default());
        assert!(result.is_err());

        Ok(())
    }
}
