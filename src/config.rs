use std::collections::HashSet;
use std::path::Path;

use anyhow::Result;
use serde::Deserialize;

use crate::severity::Severity;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutputFormat {
    Text,
    Json,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub max_level: u8,
    pub format: OutputFormat,
    pub min_severity: Severity,
    pub odoo_version: Option<String>,
    pub ignore_rules: HashSet<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            max_level: 4,
            format: OutputFormat::Text,
            min_severity: Severity::Info,
            odoo_version: None,
            ignore_rules: HashSet::new(),
        }
    }
}

#[derive(Debug, Deserialize, Default)]
struct TomlConfig {
    ignore: Option<Vec<String>>,
    odoo_version: Option<String>,
    severity: Option<String>,
    level: Option<u8>,
}

pub fn load_toml_config(path: &Path) -> Result<Config> {
    let content = std::fs::read_to_string(path)?;
    let toml_cfg: TomlConfig = toml::from_str(&content)?;

    let mut config = Config::default();

    if let Some(rules) = toml_cfg.ignore {
        config.ignore_rules = rules.into_iter().collect();
    }
    if let Some(ver) = toml_cfg.odoo_version {
        config.odoo_version = Some(ver);
    }
    if let Some(sev) = toml_cfg.severity {
        if let Some(s) = Severity::from_str_loose(&sev) {
            config.min_severity = s;
        }
    }
    if let Some(lvl) = toml_cfg.level {
        config.max_level = lvl.clamp(1, 4);
    }

    Ok(config)
}
