use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[clap(author, version, about)]
pub struct DotpressArgs {
    #[clap(subcommand)]
    pub command: DotpressSubcommand,
}

#[derive(Debug, Subcommand)]
pub enum DotpressSubcommand {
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

    /// Delete a forme. If the forme is pressed, it will be lifted first.
    Dismantle {
        /// Lift without copying back
        #[arg(short, long)]
        clean_lift: bool,

        /// Forme to dismantle
        dismantle: String,
    },
}
