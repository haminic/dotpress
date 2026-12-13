use std::{collections::HashMap, path::PathBuf};

use anyhow::Context;

use crate::{
    context::FormeStatus::Pressed,
    data::{ConfigToml, FormeToml, LedgerToml, StateToml, TomlFile},
};

const CONFIG_DIR: &'static str = "dotpress";
const CONFIG_FILE: &'static str = "config.toml";
const STATE_FILE: &'static str = ".state.toml";
const LEDGER_FILE: &'static str = ".ledger.toml";
const FORME_FILE: &'static str = "forme.toml";

#[derive(Debug)]
pub struct DotpressContext {
    pub home_dir: PathBuf,
    pub config_dir: PathBuf,
    pub dotcase_dir: PathBuf,
    pub config: ConfigToml,
    pub state: StateToml,
    pub ledger: LedgerToml,
    pub forme_cache: HashMap<String, FormeToml>,
}

impl DotpressContext {
    pub fn load_from_disk() -> anyhow::Result<Self> {
        let home_dir = dirs::home_dir().context("Home directory not found.")?;
        let config_dir = dirs::config_dir()
            .context("Config directory not found.")?
            .join(CONFIG_DIR);
        let config = ConfigToml::from_file(&config_dir.join(CONFIG_FILE))?;
        let dotcase_dir = home_dir.join(&config.dotcase_path);
        let state = StateToml::from_file(&dotcase_dir.join(STATE_FILE))?;
        let ledger = LedgerToml::from_file(&dotcase_dir.join(LEDGER_FILE))?;
        let forme_cache = HashMap::<String, FormeToml>::new();

        Ok(Self {
            home_dir,
            config_dir,
            dotcase_dir,
            config,
            state,
            ledger,
            forme_cache,
        })
    }

    pub fn ensure_forme_loaded(&mut self, name: &str) -> anyhow::Result<()> {
        if !self.forme_cache.contains_key(name) {
            if self.forme_status(name) == FormeStatus::NotFound {
                anyhow::bail!("Forme {} not found.", name);
            };

            let path = self.dotcase_dir.join(name).join(FORME_FILE);
            let forme_toml = FormeToml::from_file(&path)?;
            self.forme_cache.insert(name.to_string(), forme_toml);
        }

        Ok(())
    }

    pub fn create_forme(&mut self, name: &str) -> anyhow::Result<()> {
        if self.get_all_formes()?.contains(&name.to_string()) {
            anyhow::bail!("Forme directory already exists");
        }
        self.forme_cache
            .insert(name.to_string(), FormeToml::default());
        Ok(())
    }

    pub fn save_to_disk(&self) -> anyhow::Result<()> {
        self.config
            .save_to_file(&self.config_dir.join(CONFIG_FILE))?;
        self.state
            .save_to_file(&self.dotcase_dir.join(STATE_FILE))?;
        self.ledger
            .save_to_file(&self.dotcase_dir.join(LEDGER_FILE))?;
        for (forme_name, forme_toml) in &self.forme_cache {
            forme_toml.save_to_file(&self.dotcase_dir.join(forme_name).join(FORME_FILE))?;
        }
        Ok(())
    }

    pub fn forme_status(&self, forme: &str) -> FormeStatus {
        let forme_dir = self.dotcase_dir.join(forme);

        if !forme_dir.is_dir() {
            FormeStatus::NotFound
        } else if self.ledger.pressed_formes.contains(&forme.to_string()) {
            FormeStatus::Pressed
        } else {
            FormeStatus::Lifted
        }
    }

    pub fn get_all_formes(&self) -> anyhow::Result<Vec<String>> {
        let entries = std::fs::read_dir(&self.dotcase_dir).with_context(|| {
            format!("Failed to read directory {}.", &self.dotcase_dir.display())
        })?;

        let formes = entries
            .filter_map(|entry| {
                let entry = entry.ok()?;
                let is_dir = entry.file_type().ok()?.is_dir();
                is_dir.then(|| entry.file_name().to_string_lossy().into_owned())
            })
            .collect();

        Ok(formes)
    }

    pub fn get_pressed_formes(&self) -> Vec<&String> {
        self.ledger.pressed_formes.iter().collect()
    }

    pub fn get_and_load_working_forme(&mut self) -> anyhow::Result<String> {
        let Some(forme) = self.state.working_forme.clone() else {
            anyhow::bail!(
                "No working forme selected. Use `dotpress forme` to select or create a forme."
            )
        };

        anyhow::ensure!(
            self.forme_status(&forme) == FormeStatus::Pressed,
            "Invalid working forme. Forme does not exist or isn't pressed."
        );

        self.ensure_forme_loaded(&forme);
        Ok(forme)
    }
}

#[derive(PartialEq, Eq)]
pub enum FormeStatus {
    NotFound,
    Pressed,
    Lifted,
}
