use std::path::Path;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use crate::air::AirConfig;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub telegram: TelegramConfig,
    pub home_assistant: HomeAssistantConfig,
    /// Air quality module; omit the section to disable it.
    #[serde(default)]
    pub air: Option<AirConfig>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TelegramConfig {
    /// The only chat (group or channel) the bot posts to and listens in.
    pub chat_id: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HomeAssistantConfig {
    pub url: String,
}

/// Tokens, kept in a separate git-ignored file. Deliberately not `Debug`.
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Secrets {
    /// Required to run the bot; `check` mode works without it.
    #[serde(default)]
    pub telegram_token: String,
    pub ha_token: String,
    /// Overrides `home_assistant.url` from the config when set.
    #[serde(default)]
    pub ha_server: Option<String>,
}

fn read_yaml<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    let raw =
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    serde_yaml::from_str(&raw).with_context(|| format!("parsing {}", path.display()))
}

impl Config {
    pub fn load(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let cfg: Config = read_yaml(path)?;
        cfg.validate()
            .with_context(|| format!("invalid {}", path.display()))?;
        Ok(cfg)
    }

    fn validate(&self) -> Result<()> {
        ensure!(self.telegram.chat_id != 0, "telegram.chat_id is required");
        ensure!(
            self.home_assistant.url.starts_with("http://")
                || self.home_assistant.url.starts_with("https://"),
            "home_assistant.url must start with http:// or https://"
        );
        if let Some(air) = &self.air {
            air.validate()?;
        }
        Ok(())
    }
}

impl Secrets {
    pub fn load(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let mut s: Secrets = read_yaml(path)?;
        ensure!(
            !s.ha_token.trim().is_empty(),
            "ha_token is empty in {}",
            path.display()
        );
        // A bare host like `ha.example.com` means https.
        s.ha_server = s.ha_server.map(|url| {
            let url = url.trim().to_string();
            if url.starts_with("http://") || url.starts_with("https://") {
                url
            } else {
                format!("https://{url}")
            }
        });
        Ok(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_files_are_valid() {
        let cfg = Config::load("config.yaml.default").unwrap();
        assert!(cfg.air.is_some());
        Secrets::load("secrets.yaml.default").unwrap();
    }
}
