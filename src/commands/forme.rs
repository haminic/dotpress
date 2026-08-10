use crate::context::DotpressContext;

pub fn handle_forme(ctx: &mut DotpressContext, forme: Option<&str>) -> anyhow::Result<()> {
    match forme {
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
