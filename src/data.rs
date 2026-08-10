use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

use anyhow::Context;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use time::OffsetDateTime;

pub trait TomlFile: Serialize + DeserializeOwned + Default {
    const SCHEMA_NAME: &'static str;

    fn from_str(s: &str) -> anyhow::Result<Self> {
        toml::from_str(s)
            .with_context(|| format!("failed to parse {} TOML string", Self::SCHEMA_NAME))
    }

    fn to_string(&self) -> anyhow::Result<String> {
        toml::to_string_pretty(self)
            .with_context(|| format!("failed to serialize {} TOML", Self::SCHEMA_NAME))
    }

    // Reads the toml from file, and if file doesn't exist, return a default configuration
    fn from_file(path: impl AsRef<Path>) -> anyhow::Result<Self> {
        let path = path.as_ref();

        match std::fs::read_to_string(path) {
            Ok(content) => Self::from_str(&content),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(err) => Err(err).with_context(|| {
                format!(
                    "failed to read {} from {}",
                    Self::SCHEMA_NAME,
                    path.display()
                )
            }),
        }
    }

    // Saves the toml to file, and creates directories along the way if they don't exist
    fn save_to_file(&self, path: impl AsRef<Path>) -> anyhow::Result<()> {
        let path = path.as_ref();
        let content = self.to_string()?;

        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).with_context(|| {
                format!("failed to create directories for {}", parent.display())
            })?;
        }

        std::fs::write(path, content).with_context(|| {
            format!(
                "failed to write {} file to {}",
                Self::SCHEMA_NAME,
                path.display()
            )
        })?;

        Ok(())
    }
}

// forme.toml
#[derive(Debug, Serialize, Deserialize)]
pub struct FormeToml {
    links: Vec<PathBuf>,
}

impl TomlFile for FormeToml {
    const SCHEMA_NAME: &'static str = "forme";
}

impl Default for FormeToml {
    fn default() -> Self {
        Self { links: Vec::new() }
    }
}

// .ledger.toml
#[derive(Debug, Serialize, Deserialize)]
pub struct LedgerToml {
    pub pressed_formes: HashMap<String, FormeLedgerMetadata>,
    pub active_links: HashMap<PathBuf, String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FormeLedgerMetadata {
    pub pressed_at: OffsetDateTime,
}

impl TomlFile for LedgerToml {
    const SCHEMA_NAME: &'static str = "ledger";
}

impl Default for LedgerToml {
    fn default() -> Self {
        Self {
            pressed_formes: HashMap::new(),
            active_links: HashMap::new(),
        }
    }
}

// .state.toml
#[derive(Debug, Serialize, Deserialize)]
pub struct StateToml {
    working_forme: Option<String>,
    last_modified: OffsetDateTime,
}

impl TomlFile for StateToml {
    const SCHEMA_NAME: &'static str = "state";
}

impl StateToml {
    pub fn get_working_forme(&self) -> Option<String> {
        self.working_forme.clone()
    }

    pub fn set_working_forme(&mut self, forme: &str) {
        self.working_forme = Some(forme.to_string());
        self.last_modified = OffsetDateTime::now_utc();
    }
}

impl Default for StateToml {
    fn default() -> Self {
        Self {
            working_forme: None,
            last_modified: OffsetDateTime::now_utc(),
        }
    }
}

// config.toml
#[derive(Debug, Serialize, Deserialize)]
pub struct ConfigToml {
    pub dotcase_path: PathBuf,
}

impl TomlFile for ConfigToml {
    const SCHEMA_NAME: &'static str = "config";
}

impl Default for ConfigToml {
    fn default() -> Self {
        Self {
            dotcase_path: PathBuf::from(".dotcase"),
        }
    }
}
