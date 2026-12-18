mod adb;
mod pairing;
mod util;

use std::io::{self, IsTerminal, Write};
use std::process::ExitCode;

use adb_client::server::ADBServer;
use anyhow::Context;
use clap::{ArgAction, Parser};
use qrcode::render::unicode::Dense1x2;
use tracing::{Level, debug, error, info};
use tracing_subscriber::filter::Targets;
use tracing_subscriber::prelude::*;

use crate::pairing::Pairing;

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

fn main() -> ExitCode {
    let cli = Cli::parse();
    init_logging(cli.verbose);
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            error!("{err:#}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> anyhow::Result<()> {
    let mut server = ADBServer::default();
    adb::check_mdns(&mut server)?;
    let pairing = Pairing::generate()?;
    debug!("QR code contents: {}", pairing.qr_contents());
    let image = pairing.qr_code()?.render::<Dense1x2>().build();
    writeln!(io::stdout(), "{image}").context("cannot write the QR code")?;
    info!(
        "Scan the QR code from Developer options > Wireless debugging > Pair device with QR code"
    );
    let address = adb::pair(&mut server, &pairing)?;
    info!("Paired with {address}");
    Ok(())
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
