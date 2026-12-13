use std::path::PathBuf;

use crate::{
    cli::Runnable,
    context::DotpressContext,
    fs::{self, cast_to_repo, get_relative_path},
};

use anyhow::Context;
use clap::Args;

#[derive(Debug, Args)]
pub struct CastArgs {
    /// Files or directories to cast
    #[arg(required = true)]
    paths: Vec<PathBuf>,
    // /// [TODO] Link individual files in directories instead of the whole directory
    // #[arg(short, long)]
    // recursive: bool,
}

impl Runnable for CastArgs {
    fn run(&self, ctx: &mut DotpressContext) -> anyhow::Result<()> {
        // check for if the links in ledger prefix any path or if any path prefix the links
        let ledger = &ctx.ledger.active_links;
        for path in &self.paths {
            for (key, forme) in ledger.iter() {
                anyhow::ensure!(
                    !path.starts_with(key) && !key.starts_with(path),
                    "Path {} conflicts with pressed forme '{}' with link {}.",
                    path.display(),
                    forme,
                    key.display(),
                );
            }
        }

        let home_dir = ctx.home_dir.clone();
        let dotcase_dir = ctx.dotcase_dir.clone();
        let forme_name = ctx.get_and_load_working_forme()?;
        let forme_toml = ctx
            .forme_cache
            .get_mut(&forme_name)
            .expect("working forme should be loaded");
        for path in &self.paths {
            fs::cast_to_repo(path, &home_dir, &dotcase_dir.join(&forme_name))?;
            forme_toml.links.push(path.clone());
            ctx.ledger
                .active_links
                .insert(path.clone(), forme_name.clone());
        }

        Ok(())
    }
}
