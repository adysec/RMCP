use serde::{Deserialize, Serialize};
use std::path::Path;
use std::{fs, io};

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RmcpConfig {
    /// Example: list of enabled domains like ["core", "work"]
    pub domains: Option<Vec<String>>,
}

impl Default for RmcpConfig {
    fn default() -> Self {
        Self { domains: Some(vec!["all".to_string()]) }
    }
}

impl RmcpConfig {
    /// Load configuration from a JSON file path
    pub fn load_from_file<P: AsRef<Path>>(path: P) -> Result<Self, io::Error> {
        let data = fs::read_to_string(path)?;
        let cfg: RmcpConfig = serde_json::from_str(&data).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        Ok(cfg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;
    use std::io::Write;

    #[test]
    fn test_load_from_file() {
        let mut f = NamedTempFile::new().expect("create tmp file");
        let json = r#"{"domains":["core","work"]}"#;
        f.write_all(json.as_bytes()).expect("write");
        let cfg = RmcpConfig::load_from_file(f.path()).expect("load");
        assert_eq!(cfg.domains.unwrap(), vec!["core".to_string(), "work".to_string()]);
    }
}
