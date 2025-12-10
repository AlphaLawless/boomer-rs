use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use directories::ProjectDirs;

#[derive(Debug, Clone)]
pub struct Config {
    pub min_scale: f32,
    pub scroll_speed: f32,
    pub drag_friction: f32,
    pub scale_friction: f32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            min_scale: 0.01,
            scroll_speed: 1.5,
            drag_friction: 6.0,
            scale_friction: 4.0,
        }
    }
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        let file = fs::File::open(path)
            .with_context(|| format!("Failed to open config file: {}", path.display()))?;

        let reader = BufReader::new(file);
        let mut config = Config::default();

        for (line_num, line) in reader.lines().enumerate() {
            let line = line?;
            let line = line.trim();

            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            let Some((key, value)) = line.split_once('=') else {
                anyhow::bail!("Invalid config line {}: {line}", line_num + 1);
            };

            let key = key.trim();
            let value = value.trim();

            match key {
                "min_scale" => {
                    config.min_scale = value
                        .parse()
                        .with_context(|| format!("Invalid min_scale value: {value}"))?;
                }
                "scroll_speed" => {
                    config.scroll_speed = value
                        .parse()
                        .with_context(|| format!("Invalid scroll_speed value: {value}"))?;
                }
                "drag_friction" => {
                    config.drag_friction = value
                        .parse()
                        .with_context(|| format!("Invalid drag_friction value: {value}"))?;
                }
                "scale_friction" => {
                    config.scale_friction = value
                        .parse()
                        .with_context(|| format!("Invalid scale_friction value: {value}"))?;
                }
                _ => {
                    anyhow::bail!("Unknown config key: {key}");
                }
            }
        }

        Ok(config)
    }

    pub fn generate_default(path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create config directory: {}", parent.display()))?;
        }

        let config = Config::default();
        let mut file = fs::File::create(path)
            .with_context(|| format!("Failed to create config file: {}", path.display()))?;

        writeln!(file, "# Boomer configuration")?;
        writeln!(file, "min_scale = {}", config.min_scale)?;
        writeln!(file, "scroll_speed = {}", config.scroll_speed)?;
        writeln!(file, "drag_friction = {}", config.drag_friction)?;
        writeln!(file, "scale_friction = {}", config.scale_friction)?;

        Ok(())
    }

    pub fn default_path() -> PathBuf {
        ProjectDirs::from("", "", "boomer").map_or_else(
            || {
                dirs::home_dir()
                    .unwrap_or_else(|| PathBuf::from("."))
                    .join(".config")
                    .join("boomer")
                    .join("config")
            },
            |dirs| dirs.config_dir().join("config"),
        )
    }
}
