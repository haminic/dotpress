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
    /// Switch to a new forme
    Forme {
        /// The forme to switch into
        forme: String,
    },

    /// Cast a target to the current forme
    Cast {
        /// Whether or not to cast individual files inside or the whole directory
        // [TODO]
        // #[arg(short, long)]
        // recursive: bool,

        /// Files or directories to cast
        #[arg(required = true)]
        path: Vec<PathBuf>,
    },

    /// Uncast a symlink from the current forme
    Uncast {
        /// Whether or not to uncast individual files inside or the whole directory
        // [TODO]
        // #[arg(short, long)]
        // recursive: bool,

        /// Symlinks to uncast
        #[arg(required = true)]
        path: Vec<PathBuf>,
    },

    /// Print a forme or an edition
    Print {
        /// Forme or edition to print
        target: String,
    },

    /// Unprint a forme or an edition
    Unprint {
        /// Forme or edition to unprint
        target: String,
    },

    /// Delete a forme or an edition
    Destroy {
        /// Forme or edition to destroy
        target: String,
    },
}
