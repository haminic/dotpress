use crate::{
    cli::Runnable,
    context::{DotpressContext, FormeStatus},
};

use clap::Args;

#[derive(Debug, Args)]
pub struct FormeArgs {
    /// The forme to switch into
    forme: Option<String>,

    /// Create new forme and press it if forme doesn't exist
    #[arg(short, long)]
    new: bool,
}

impl Runnable for FormeArgs {
    fn run(&self, ctx: &mut DotpressContext) -> anyhow::Result<()> {
        let Some(name) = &self.forme else {
            let name = ctx
                .state
                .get_working_forme()
                .cloned()
                .unwrap_or("None".to_string());
            println!("Current working forme: {}", name);
            return Ok(());
        };

        match (ctx.forme_status(&name), self.new) {
            // new forme requested
            (FormeStatus::NotFound, true) => {
                ctx.create_forme(&name);
                ctx.state.set_working_forme(&name);
                ctx.ledger.pressed_formes.insert(name.to_string());
                println!("Created and pressed a new forme '{name}'.");
            }

            // forme doesn't exist, and no --new
            (FormeStatus::NotFound, false) => {
                anyhow::bail!("Forme '{name}' does not exist. Use --new to create it.");
            }

            // forme is lifted -> must press first
            (FormeStatus::Lifted, _) => {
                anyhow::bail!(
                    "Forme '{name}' is lifted. Press it first with `dotpress press {name}`."
                );
            }

            // switch to active pressed forme
            (FormeStatus::Pressed, _) => {
                ctx.state.set_working_forme(&name);
                println!("Switched working forme to '{name}'.");
            }
        }
        Ok(())
    }
}
