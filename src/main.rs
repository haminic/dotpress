use clap::Parser;

mod cli;
mod commands;
mod context;
mod data;
mod fs;

use cli::DotpressCommand;

use crate::{cli::Runnable, context::DotpressContext};

fn main() -> anyhow::Result<()> {
    let command = DotpressCommand::parse();
    let mut ctx = DotpressContext::load_from_disk()?;

    command.run(&mut ctx)?;
    ctx.save_to_disk()?;
    Ok(())
}
