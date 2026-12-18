// adb-pairqr: pair Android devices for Wireless Debugging by QR code.
// Copyright (C) 2026 Simone Cimarelli
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

mod adb;
mod pairing;
mod util;

use std::io::{self, IsTerminal, Write};
use std::net::Ipv4Addr;
use std::process::ExitCode;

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
    /// IPv4 address of the ADB server [default: 127.0.0.1]. Disables starting
    /// the server if it isn't running
    #[arg(short = 'H', long, value_name = "IPV4")]
    host: Option<Ipv4Addr>,
    /// Port of the ADB server [default: 5037]. Disables starting the server if
    /// it isn't running
    #[arg(short = 'P', long)]
    port: Option<u16>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    init_logging(cli.verbose);
    match run(&cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            error!("{err:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: &Cli) -> anyhow::Result<()> {
    let mut server = adb::server(cli.host, cli.port)?;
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
