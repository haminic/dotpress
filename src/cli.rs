use std::path::PathBuf;

use clap::{Parser, Subcommand};

use crate::{commands, context::DotpressContext};

#[derive(Debug, Parser)]
#[clap(author, version, about)]
pub struct DotpressCommand {
    #[clap(subcommand)]
    pub action: DotpressAction,
}

#[derive(Debug, Subcommand)]
pub enum DotpressAction {
    /// Switch to a new forme. Displays the current working forme if no forme is provided
    Forme {
        /// The forme to switch into
        forme: Option<String>,
    },

    /// Cast a target to the current forme
    Cast {
        /// Link individual files in directories instead of the whole directory
        #[arg(short, long)]
        recursive: bool,

        /// Files or directories to cast
        #[arg(required = true)]
        path: Vec<PathBuf>,
    },

    /// Uncast a symlink from the current forme
    Uncast {
        /// Symlinks to uncast
        #[arg(required = true)]
        path: Vec<PathBuf>,
    },

    /// Press a forme or an edition
    Press {
        /// Forme or edition to print
        target: String,
    },

    /// Lift a forme or an edition
    Lift {
        /// Lift without copying back
        #[arg(short, long)]
        clean_lift: bool,

        /// Forme or edition to unprint
        target: String,
    },

    /// Delete a forme. If the forme is pressed, it will be lifted first
    Dismantle {
        /// Lift without copying back
        #[arg(short, long)]
        clean_lift: bool,

        /// Forme to dismantle
        dismantle: String,
    },

    /// Bind formes into an edition
    Bind {
        /// The edition to create or append formes to
        edition: String,

        /// Formes to append into the edition
        formes: Vec<String>,
    },

    /// Remove formes from an edition. If no formes are provided, delete the entire edition.
    Unbind {
        /// The edition to remove formes from
        edition: String,

        /// Formes to remove from the edition
        formes: Vec<String>,
    },
}

impl DotpressCommand {
    pub fn run(&self, ctx: &mut DotpressContext) -> anyhow::Result<()> {
        use DotpressAction as Dot;
        match &self.action {
            Dot::Forme { forme } => commands::forme::handle_forme(ctx, forme.as_deref()),
            _ => {
                anyhow::bail!("Command not implemented yet")
            }
        }
    }
}
