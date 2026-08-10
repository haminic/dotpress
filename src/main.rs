use anyhow::Result;
use clap::Parser;

mod cli;
mod commands;
mod context;
mod data;

use cli::DotpressCommand;

use crate::context::DotpressContext;

fn main() -> Result<()> {
    let command = DotpressCommand::parse();
    let mut ctx = DotpressContext::load_from_disk()?;

    println!("{:?}", command);
    println!("{:?}", ctx);

    command.run(&mut ctx);

    ctx.save_to_disk()?;
    Ok(())
}
