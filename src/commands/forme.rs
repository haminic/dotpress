use crate::{cli::Runnable, context::DotpressContext};

use clap::Args;

#[derive(Debug, Args)]
pub struct FormeArgs {
    /// The forme to switch into
    forme: Option<String>,
}

impl Runnable for FormeArgs {
    fn run(&self, ctx: &mut DotpressContext) -> anyhow::Result<()> {
        match &self.forme {
            None => {
                let forme = ctx.state.get_working_forme().unwrap_or("None".to_string());
                println!("Current working forme: {}", forme);
            }
            Some(forme) => {
                ctx.state.set_working_forme(forme);
                println!("Switched to forme: {}", forme);
            }
        }
        Ok(())
    }
}
