use serde::Deserialize;
use std::fs;
use std::path::Path;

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
}
