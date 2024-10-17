mod init;
use crate::init::{Cli, Commands};
use clap::Parser;

fn main() {
    let cli = Cli::parse();

    if let Some(name) = cli.name.as_deref() {
        println!("Hello, {}!", name);
    }

    match &cli.command {
        Some(Commands::Test { list }) => {
            if *list {
                println!("Listing test values");
            } else {
                println!("Testing");
            }
        }
        None => {}
    }
}
