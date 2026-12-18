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

//! Pairing through the ADB server, which discovers devices over mDNS.

use std::net::{Ipv4Addr, SocketAddrV4};
use std::thread;
use std::time::Duration;

use adb_client::server::ADBServer;
use anyhow::{Context, ensure};
use tracing::{debug, trace};

use crate::pairing::Pairing;

/// ADB server's address unless given otherwise, as in adb.
const DEFAULT_HOST: Ipv4Addr = Ipv4Addr::LOCALHOST;
const DEFAULT_PORT: u16 = 5037;

/// mDNS service type devices advertise while waiting to be paired, as the ADB
/// server reports it.
const PAIRING_SERVICE_TYPE: &str = "_adb-tls-pairing._tcp";
/// How often to ask the ADB server whether the device has shown up.
const POLL_INTERVAL: Duration = Duration::from_secs(5);

/// The ADB server at `host` and `port`, defaulting to adb's own defaults.
///
/// Only when neither is given is the server started if it isn't running, as
/// `adb_client` does with a plain `adb start-server`, which can't be told where
/// to listen. Otherwise, fails if `adb_client` would start it, that is if the
/// address is local and no server is running there. A remote server that isn't
/// reachable fails on the first request instead.
pub fn server(host: Option<Ipv4Addr>, port: Option<u16>) -> anyhow::Result<ADBServer> {
    if host.is_none() && port.is_none() {
        return Ok(ADBServer::default());
    }
    let address = SocketAddrV4::new(host.unwrap_or(DEFAULT_HOST), port.unwrap_or(DEFAULT_PORT));
    debug!("ADB server at {address}");
    let server = ADBServer::new(address);
    ensure!(
        !server.should_start_server(),
        "no ADB server is running at {address} (it's only started automatically when \
         neither -H nor -P is given)"
    );
    Ok(server)
}

/// Address of `server`, also when created with [`ADBServer::default`], whose
/// address is the same as ours.
fn address(server: &ADBServer) -> SocketAddrV4 {
    server
        .socket_addr()
        .unwrap_or(SocketAddrV4::new(DEFAULT_HOST, DEFAULT_PORT))
}

/// Fails unless the ADB server can discover devices over mDNS, which pairing
/// relies on.
pub fn check_mdns(server: &mut ADBServer) -> anyhow::Result<()> {
    let available = server.mdns_check().with_context(|| {
        format!(
            "cannot ask the ADB server at {} whether mDNS discovery is available",
            address(server)
        )
    })?;
    ensure!(
        available,
        "the ADB server's mDNS discovery is unavailable, see `adb mdns check`"
    );
    Ok(())
}

/// Waits for the device that scanned the QR code for `pairing` to advertise
/// itself, however long it takes, then pairs with it. Returns the address it
/// was paired at.
pub fn pair(server: &mut ADBServer, pairing: &Pairing) -> anyhow::Result<SocketAddrV4> {
    let address = wait_for_device(server, pairing.service_name())?;
    debug!("Pairing with {address}");
    server
        .pair(address, pairing.password().to_owned())
        .with_context(|| format!("cannot pair with {address}"))?;
    Ok(address)
}

fn wait_for_device(server: &mut ADBServer, service_name: &str) -> anyhow::Result<SocketAddrV4> {
    loop {
        let services = server
            .mdns_services()
            .context("cannot list the mDNS services discovered by the ADB server")?;
        trace!("mDNS services: {services:?}");
        if let Some(service) = services
            .iter()
            .find(|s| s.reg_type == PAIRING_SERVICE_TYPE && s.service_name == service_name)
        {
            return Ok(service.socket_v4);
        }
        thread::sleep(POLL_INTERVAL);
    }
}
