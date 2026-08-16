use std::path::PathBuf;

use crate::{
    cli::Runnable,
    context::DotpressContext,
    fs::{cast_to_repo, get_relative_path},
};

use clap::Args;

#[derive(Debug, Args)]
pub struct CastArgs {
    /// Files or directories to cast
    #[arg(required = true)]
    paths: Vec<PathBuf>,

    /// Link individual files in directories instead of the whole directory
    #[arg(short, long)]
    recursive: bool,
}

impl Runnable for CastArgs {
    fn run(&self, ctx: &mut DotpressContext) -> anyhow::Result<()> {
        todo!()
    }
}
