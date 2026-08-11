use crate::{cli::Runnable, context::DotpressContext};

use clap::Args;

#[derive(Debug, Args)]
pub struct LiftArgs {
    /// Lift without copying back
    #[arg(short, long)]
    clean_lift: bool,

    /// Forme or edition to unprint
    target: String,
}

impl Runnable for LiftArgs {
    fn run(&self, ctx: &mut DotpressContext) -> anyhow::Result<()> {
        todo!()
    }
}
