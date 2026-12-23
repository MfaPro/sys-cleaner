use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Default, Deserialize)]
pub struct Config {
    pub whitelist: Vec<String>,
    pub custom_targets: Vec<String>,
}

impl Config {
    pub fn load(path: Option<&Path>) -> Result<Config, String> {
        let config_path = match path {
            Some(p) => p.to_path_buf(),
            None => {
                let home = match std::env::var("HOME") {
                    Ok(h) => h,
                    Err(e) => return Err(format!("HOME env var not found: {}", e)),
                };
                Path::new(&home)
                    .join(".config")
                    .join("sys-cleaner")
                    .join("config.toml")
            }
        };

        let content = match fs::read_to_string(&config_path) {
            Ok(c) => c,
            Err(e) => match e.kind() {
                std::io::ErrorKind::NotFound => return Ok(Config::default()),
                _ => return Err(format!("cannot read {}: {}", config_path.display(), e)),
            },
        };

        let config: Config = match toml::from_str(&content) {
            Ok(c) => c,
            Err(e) => return Err(format!("failed to parse config: {}", e)),
        };

        config.validate()?;
        Ok(config)
    }

    pub fn validate(&self) -> Result<(), String> {
        for entry in &self.whitelist {
            if entry.starts_with('/') || entry.contains("..") {
                return Err(format!("invalid whitelist entry '{}'", entry));
            }
        }

        for target in &self.custom_targets {
            if target.is_empty() || target.contains('/') || target.contains("..") {
                return Err(format!("invalid target '{}'", target));
            }
        }

        Ok(())
    }
}

#[derive(Debug)]
pub struct WhitelistChecker {
    root: PathBuf,
    whitelist_rel: Vec<PathBuf>,
}

impl WhitelistChecker {
    pub fn new(root: &Path, whitelist: &[String]) -> Result<Self, String> {
        let root_canonical = fs::canonicalize(root).map_err(|e| format!("cannot canonicalize root: {}", e))?;
        let mut whitelist_rel = Vec::new();
        for entry in whitelist {
            if entry.is_empty() || entry.starts_with('/') || entry.contains("..") {
                return Err(format!("invalid whitelist entry '{}'", entry));
            }
            let rel = PathBuf::from(entry);
            whitelist_rel.push(rel);
        }
        Ok(Self { root: root_canonical, whitelist_rel })
    }

    pub fn is_whitelisted(&self, path: &Path) -> bool {
        let p = path.to_path_buf();
        let rel = match p.strip_prefix(&self.root) {
            Ok(r) => r,
            Err(_) => return false,
        };
        for w in &self.whitelist_rel {
            if rel.starts_with(w) {
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_load_missing_file_returns_default() {
        let temp_dir = TempDir::new().unwrap();
        let missing_path = temp_dir.path().join("config.toml");

        let config = Config::load(Some(&missing_path)).unwrap();
        assert!(config.whitelist.is_empty());
        assert!(config.custom_targets.is_empty());
    }

    #[test]
    fn test_load_valid_toml() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("config.toml");

        let content = r#"
whitelist = ["backup/critical"]
custom_targets = ["dist"]
"#;
        fs::write(&config_path, content).unwrap();

        let config = Config::load(Some(&config_path)).unwrap();
        assert_eq!(config.whitelist, vec!["backup/critical"]);
        assert_eq!(config.custom_targets, vec!["dist"]);
    }

    #[test]
    fn test_whitelist_parent_dir_rejected() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("config.toml");

        let content = r#"
whitelist = ["../x"]
custom_targets = []
"#;
        fs::write(&config_path, content).unwrap();

        let result = Config::load(Some(&config_path));
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("invalid whitelist entry"));
    }

    #[test]
    fn test_whitelist_absolute_rejected() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("config.toml");

        let content = r#"
whitelist = ["/tmp"]
custom_targets = []
"#;
        fs::write(&config_path, content).unwrap();

        let result = Config::load(Some(&config_path));
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("invalid whitelist entry"));
    }

    #[test]
    fn test_custom_target_with_slash_rejected() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("config.toml");

        let content = r#"
whitelist = []
custom_targets = ["dist/build"]
"#;
        fs::write(&config_path, content).unwrap();

        let result = Config::load(Some(&config_path));
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("invalid target"));
    }

    #[test]
    fn test_whitelist_checker_rejects_bad_entries() {
        let temp_dir = TempDir::new().unwrap();
        let root_path = temp_dir.path();

        assert!(
            WhitelistChecker::new(root_path, &["../x".to_string()]).is_err()
                && WhitelistChecker::new(root_path, &["../x".to_string()])
                    .unwrap_err()
                    .contains("invalid whitelist entry")
        );
        assert!(
            WhitelistChecker::new(root_path, &["/tmp".to_string()]).is_err()
                && WhitelistChecker::new(root_path, &["/tmp".to_string()])
                    .unwrap_err()
                    .contains("invalid whitelist entry")
        );
    }

    #[test]
    fn test_whitelist_checker_basic() {
        let temp_dir = TempDir::new().unwrap();
        let root_path = temp_dir.path().canonicalize().unwrap();
        fs::create_dir_all(&root_path).unwrap();

        let backup_dir = root_path.join("backup");
        fs::create_dir_all(&backup_dir).unwrap();
        let critical_dir = backup_dir.join("critical");
        fs::create_dir_all(&critical_dir).unwrap();

        fs::write(backup_dir.join("other.txt"), b"").unwrap();
        fs::write(critical_dir.join("x.txt"), b"").unwrap();

        let whitelist = vec!["backup/critical".to_string()];
        let checker = WhitelistChecker::new(&root_path, &whitelist).unwrap();

        let file_path = critical_dir.join("x.txt");
        assert!(checker.is_whitelisted(&file_path));

        let other_path = backup_dir.join("other.txt");
        assert!(!checker.is_whitelisted(&other_path));

        let out_path = temp_dir.path().join("outside.txt");
        fs::write(&out_path, b"").unwrap();
        assert!(!checker.is_whitelisted(&out_path));
    }
}
