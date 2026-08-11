use crate::{cli::Runnable, context::DotpressContext};

use clap::Args;

#[derive(Debug, Args)]
pub struct PressArgs {
    /// Forme or edition to print
    target: String,
}

impl Runnable for PressArgs {
    fn run(&self, ctx: &mut DotpressContext) -> anyhow::Result<()> {
        todo!()
    }
}
