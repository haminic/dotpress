use std::path::PathBuf;

use crate::{cli::Runnable, context::DotpressContext};

use clap::Args;

#[derive(Debug, Args)]
pub struct UncastArgs {
    /// Symlinks to uncast
    #[arg(required = true)]
    path: Vec<PathBuf>,
}

impl Runnable for UncastArgs {
    fn run(&self, ctx: &mut DotpressContext) -> anyhow::Result<()> {
        todo!()
    }
}
