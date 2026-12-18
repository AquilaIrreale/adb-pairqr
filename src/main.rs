mod adb;
mod pairing;
mod util;

use std::io::{self, IsTerminal, Write};
use std::process::ExitCode;

use adb_client::server::ADBServer;
use anyhow::Context;
use clap::{ArgAction, Parser};
use qrcode::render::unicode::Dense1x2;
use termcolor::{BufferWriter, Color, ColorChoice, ColorSpec, WriteColor};
use tracing::{Level, debug, error, info, warn};
use tracing_subscriber::filter::Targets;
use tracing_subscriber::prelude::*;

use crate::pairing::Pairing;

/// Black in the 256-colour palette. Unlike the basic black, terminal themes
/// don't usually redefine it.
const BLACK: Color = Color::Ansi256(16);
/// White in the 256-colour palette, see [`BLACK`].
const WHITE: Color = Color::Ansi256(231);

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
    print_qr_code(&image).context("cannot write the QR code")?;
    info!(
        "Scan the QR code from Developer options > Wireless debugging > Pair device with QR code"
    );
    let address = adb::pair(&mut server, &pairing)?;
    info!("Paired with {address}");
    Ok(())
}

/// Prints a rendered QR code on stdout, in one write. On a terminal, it is
/// explicitly black on white, as QR codes are meant to be, whatever the
/// terminal's theme. Colours are reset at the end of each line, so that
/// nothing else gets the background colour. Elsewhere, there's no telling how
/// it will be viewed: it's printed without colours, with the block characters
/// as dark modules, as on paper.
fn print_qr_code(image: &str) -> io::Result<()> {
    let choice = if io::stdout().is_terminal() {
        ColorChoice::Always
    } else {
        warn!(
            "stdout is not a terminal: the QR code is printed without colours, so it may look \
             inverted if viewed in a dark-themed application"
        );
        ColorChoice::Never
    };
    let writer = BufferWriter::stdout(choice);
    let mut buffer = writer.buffer();
    let mut colors = ColorSpec::new();
    colors.set_fg(Some(BLACK)).set_bg(Some(WHITE));
    // Keep the QR code clear of whatever is around it, in the terminal's own
    // colours, so that it doesn't look cramped on dark themes.
    writeln!(buffer)?;
    for line in image.lines() {
        buffer.write_all(b"  ")?;
        buffer.set_color(&colors)?;
        buffer.write_all(line.as_bytes())?;
        buffer.reset()?;
        writeln!(buffer)?;
    }
    writeln!(buffer)?;
    writer.print(&buffer)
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
