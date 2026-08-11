use clap::{Parser, Subcommand};
use enum_dispatch::enum_dispatch;

use crate::{
    commands::{
        cast::CastArgs, forme::FormeArgs, lift::LiftArgs, press::PressArgs, uncast::UncastArgs,
    },
    context::DotpressContext,
};

#[enum_dispatch]
pub trait Runnable {
    fn run(&self, ctx: &mut DotpressContext) -> anyhow::Result<()>;
}

#[derive(Debug, Parser)]
#[clap(author, version, about)]
pub struct DotpressCommand {
    #[clap(subcommand)]
    pub action: DotpressAction,
}

#[enum_dispatch(Runnable)]
#[derive(Debug, Subcommand)]
pub enum DotpressAction {
    /// Switch to a new forme. Displays the current working forme if no forme is provided
    Forme(FormeArgs),
    /// Cast a target to the current forme
    Cast(CastArgs),
    /// Uncast a symlink from the current forme
    Uncast(UncastArgs),
    /// Press a forme or an edition
    Press(PressArgs),
    /// Lift a forme or an edition
    Lift(LiftArgs),
    // /// Delete a forme. If the forme is pressed, it will be lifted first
    // Dismantle(DismantleArgs)
    // /// Bind formes into an edition
    // Bind(BindArgs),
    // /// Remove formes from an edition. If no formes are provided, delete the entire edition.
    // Unbind(UnbindArgs),
}

impl Runnable for DotpressCommand {
    fn run(&self, ctx: &mut DotpressContext) -> anyhow::Result<()> {
        self.action.run(ctx)
    }
}
