use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::tui::{graph_style::GraphStyle, theme::ThemeVariant};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub theme: ThemeVariant,
    #[serde(default)]
    pub graph_style: GraphStyle,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thermal_sensor: Option<String>,
    #[serde(default = "default_tick_interval")]
    pub tick_interval_ms: u64,
}

fn default_tick_interval() -> u64 {
    1000
}

impl Default for Config {
    fn default() -> Self {
        Self {
            theme: ThemeVariant::Default,
            graph_style: GraphStyle::default(),
            thermal_sensor: None,
            tick_interval_ms: 1000,
        }
    }
}

impl Config {
    /// Load configuration from file, or create default if it doesn't exist
    pub fn load_or_create() -> color_eyre::Result<Self> {
        match load_config() {
            Ok(config) => Ok(config),
            Err(_) => {
                // First startup or invalid config - create default
                let config = Config::default();
                config.save()?;
                Ok(config)
            }
        }
    }

    /// Save configuration to file
    pub fn save(&self) -> color_eyre::Result<()> {
        let config_path = config_path()?;
        let content = toml::to_string_pretty(self)?;
        fs::write(&config_path, content)?;
        Ok(())
    }

    /// Update the theme and save
    pub fn set_theme(&mut self, theme: ThemeVariant) -> color_eyre::Result<()> {
        self.theme = theme;
        self.save()
    }

    /// Update the tick interval and save
    pub fn set_tick_interval(&mut self, tick_interval_ms: u64) -> color_eyre::Result<()> {
        self.tick_interval_ms = tick_interval_ms;
        self.save()
    }
}

/// Get the config file path
#[cfg(not(test))]
fn config_path() -> color_eyre::Result<PathBuf> {
    let data_dir = dirs::data_local_dir()
        .ok_or_else(|| color_eyre::eyre::eyre!("Could not determine local data directory"))?;

    let config_dir = data_dir.join("framework-tool-tui");
    fs::create_dir_all(&config_dir)?;

    Ok(config_dir.join("config.toml"))
}

#[cfg(test)]
fn config_path() -> color_eyre::Result<PathBuf> {
    // Test threads keep their own directory alive across config loads and saves.
    thread_local! {
        static CONFIG_DIR: std::io::Result<tempfile::TempDir> = tempfile::tempdir();
    }

    CONFIG_DIR.with(|dir| match dir {
        Ok(dir) => Ok(dir.path().join("config.toml")),
        Err(error) => Err(color_eyre::eyre::eyre!(
            "Could not create temporary config directory: {error}"
        )),
    })
}

fn load_config() -> color_eyre::Result<Config> {
    let config_path = config_path()?;
    let content = fs::read_to_string(&config_path)?;
    let config = toml::from_str::<Config>(&content)?;

    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_persists_within_a_test_and_stays_isolated_between_threads() {
        let mut config = Config::load_or_create().unwrap();
        config.set_theme(ThemeVariant::Framework).unwrap();
        let path = config_path().unwrap();

        assert_eq!(
            Config::load_or_create().unwrap().theme,
            ThemeVariant::Framework
        );

        let other_path = std::thread::spawn(|| {
            assert_eq!(
                Config::load_or_create().unwrap().theme,
                ThemeVariant::Default
            );
            config_path().unwrap()
        })
        .join()
        .unwrap();

        assert_ne!(other_path, path);
        assert!(!other_path.exists());
        assert_eq!(
            Config::load_or_create().unwrap().theme,
            ThemeVariant::Framework
        );
    }
}
