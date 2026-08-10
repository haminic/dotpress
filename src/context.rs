use std::path::PathBuf;

use anyhow::Context;

use crate::data::{ConfigToml, LedgerToml, StateToml, TomlFile};

const CONFIG_DIR: &'static str = "dotpress";
const CONFIG_FILE: &'static str = "config.toml";
const STATE_FILE: &'static str = ".state.toml";
const LEDGER_FILE: &'static str = "ledger.toml";

#[derive(Debug)]
pub struct DotpressContext {
    pub config_dir: PathBuf,
    pub dotcase_dir: PathBuf,
    pub config: ConfigToml,
    pub state: StateToml,
    pub ledger: LedgerToml,
}

impl DotpressContext {
    pub fn load_from_disk() -> anyhow::Result<Self> {
        let home_dir = dirs::home_dir().context("home directory not found")?;
        let config_dir = dirs::config_dir()
            .context("config directory not found")?
            .join(CONFIG_DIR);
        let config = ConfigToml::from_file(config_dir.join(CONFIG_FILE))?;
        let dotcase_dir = home_dir.join(&config.dotcase_path);
        let state = StateToml::from_file(dotcase_dir.join(STATE_FILE))?;
        let ledger = LedgerToml::from_file(dotcase_dir.join(LEDGER_FILE))?;

        Ok(Self {
            config_dir,
            dotcase_dir,
            config,
            state,
            ledger,
        })
    }

    pub fn save_to_disk(&self) -> anyhow::Result<()> {
        self.config
            .save_to_file(self.config_dir.join(CONFIG_FILE))?;
        self.state.save_to_file(self.dotcase_dir.join(STATE_FILE))?;
        self.ledger
            .save_to_file(self.dotcase_dir.join(LEDGER_FILE))?;
        Ok(())
    }
}
