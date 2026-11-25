use std::io::{self, IsTerminal};

use clap::{ArgAction, Parser};
use tracing::Level;
use tracing_subscriber::filter::Targets;
use tracing_subscriber::prelude::*;

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[arg(
        short,
        long,
        action = ArgAction::Count,
        help = concat!(
            "Log more: -v for ",
            env!("CARGO_PKG_NAME"),
            "'s debug messages, -vv to include dependencies, -vvv for everything",
        ),
    )]
    verbose: u8,
}

fn main() {
    let cli = Cli::parse();
    init_logging(cli.verbose);
}

/// Logs to stderr.
fn init_logging(verbosity: u8) {
    let filter = match verbosity {
        0 => Targets::new().with_default(Level::INFO),
        1 => Targets::new()
            .with_default(Level::INFO)
            .with_target(env!("CARGO_CRATE_NAME"), Level::DEBUG),
        2 => Targets::new().with_default(Level::DEBUG),
        _ => Targets::new().with_default(Level::TRACE),
    };
    let format = tracing_subscriber::fmt::layer()
        .with_writer(io::stderr)
        .without_time()
        // Name the module once dependencies log too, to tell them apart.
        .with_target(verbosity >= 2)
        .with_ansi(io::stderr().is_terminal());
    tracing_subscriber::registry()
        .with(format)
        .with(filter)
        .init();
}
