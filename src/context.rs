use std::{collections::HashMap, path::PathBuf};

use anyhow::Context;

use crate::data::{ConfigToml, FormeToml, LedgerToml, StateToml, TomlFile};

const CONFIG_DIR: &'static str = "dotpress";
const CONFIG_FILE: &'static str = "config.toml";
const STATE_FILE: &'static str = ".state.toml";
const LEDGER_FILE: &'static str = "ledger.toml";
const FORME_FILE: &'static str = "forme.toml";

#[derive(Debug)]
pub struct DotpressContext {
    pub config_dir: PathBuf,
    pub dotcase_dir: PathBuf,
    pub config: ConfigToml,
    pub state: StateToml,
    pub ledger: LedgerToml,
    pub formes: HashMap<String, FormeToml>,
}

impl DotpressContext {
    pub fn load_from_disk() -> anyhow::Result<Self> {
        let home_dir = dirs::home_dir().context("home directory not found")?;
        let config_dir = dirs::config_dir()
            .context("config directory not found")?
            .join(CONFIG_DIR);
        let config = ConfigToml::from_file(&config_dir.join(CONFIG_FILE))?;
        let dotcase_dir = home_dir.join(&config.dotcase_path);
        let state = StateToml::from_file(&dotcase_dir.join(STATE_FILE))?;
        let ledger = LedgerToml::from_file(&dotcase_dir.join(LEDGER_FILE))?;
        let formes = HashMap::<String, FormeToml>::new();

        Ok(Self {
            config_dir,
            dotcase_dir,
            config,
            state,
            ledger,
            formes,
        })
    }

    pub fn load_forme_mut(&mut self, forme_name: &str) -> anyhow::Result<&mut FormeToml> {
        use std::collections::hash_map::Entry;
        match self.formes.entry(forme_name.to_string()) {
            Entry::Occupied(entry) => Ok(entry.into_mut()),
            Entry::Vacant(entry) => {
                let path = self.dotcase_dir.join(forme_name).join(FORME_FILE);
                let forme_toml = FormeToml::from_file(&path)?;
                Ok(entry.insert(forme_toml))
            }
        }
    }

    pub fn load_forme(&mut self, forme_name: &str) -> anyhow::Result<&FormeToml> {
        self.load_forme_mut(forme_name).map(|f| &*f)
    }

    pub fn save_to_disk(&self) -> anyhow::Result<()> {
        self.config
            .save_to_file(&self.config_dir.join(CONFIG_FILE))?;
        self.state
            .save_to_file(&self.dotcase_dir.join(STATE_FILE))?;
        self.ledger
            .save_to_file(&self.dotcase_dir.join(LEDGER_FILE))?;
        for (forme_name, forme_toml) in &self.formes {
            forme_toml.save_to_file(&self.dotcase_dir.join(forme_name).join(FORME_FILE))?;
        }
        Ok(())
    }
}
