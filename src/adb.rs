//! Pairing through the ADB server, which discovers devices over mDNS.

use std::net::SocketAddrV4;
use std::thread;
use std::time::Duration;

use adb_client::server::ADBServer;
use anyhow::{Context, ensure};
use tracing::{debug, trace};

use crate::pairing::Pairing;

/// mDNS service type devices advertise while waiting to be paired, as the ADB
/// server reports it.
const PAIRING_SERVICE_TYPE: &str = "_adb-tls-pairing._tcp";
/// How often to ask the ADB server whether the device has shown up.
const POLL_INTERVAL: Duration = Duration::from_secs(5);

/// Fails unless the ADB server can discover devices over mDNS, which pairing
/// relies on.
pub fn check_mdns(server: &mut ADBServer) -> anyhow::Result<()> {
    let available = server
        .mdns_check()
        .context("cannot ask the ADB server whether mDNS discovery is available")?;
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
