use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct Config {
    pub api_key: Option<String>,
    pub model: Option<String>,
    pub base_url: Option<String>,
}

fn config_path() -> Result<PathBuf> {
    let dir = dirs::home_dir()
        .ok_or_else(|| anyhow!("no home dir"))?
        .join(".kimi-code");
    std::fs::create_dir_all(&dir)?;
    Ok(dir.join("config.json"))
}

pub fn load() -> Result<Config> {
    let path = config_path()?;
    if !path.exists() {
        return Ok(Config::default());
    }
    let text = std::fs::read_to_string(&path)?;
    Ok(serde_json::from_str(&text).unwrap_or_default())
}

pub fn save(cfg: &Config) -> Result<()> {
    let path = config_path()?;
    std::fs::write(path, serde_json::to_string_pretty(cfg)?)?;
    Ok(())
}

pub fn resolve_api_key(cfg: &Config) -> Option<String> {
    std::env::var("MOONSHOT_API_KEY")
        .ok()
        .or_else(|| std::env::var("KIMI_API_KEY").ok())
        .or_else(|| cfg.api_key.clone())
}

pub fn resolve_model(cfg: &Config) -> String {
    std::env::var("KIMI_MODEL")
        .ok()
        .or_else(|| cfg.model.clone())
        .unwrap_or_else(|| "kimi-k2-0711-preview".to_string())
}
