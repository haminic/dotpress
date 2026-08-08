use clap::Parser;

mod cli;
use cli::{DotpressArgs, DotpressSubcommand};

fn main() {
    let args = DotpressArgs::parse();

    println!("{:?}", args);
}
