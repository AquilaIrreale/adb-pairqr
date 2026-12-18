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

//! Credentials for pairing over Wi-Fi, as Android Studio generates them for
//! its QR codes.

use anyhow::Context;
use qrcode::{EcLevel, QrCode};
use rand::SeedableRng;
use rand::rngs::{StdRng, SysRng};

use crate::util::random_string;

/// Identifies this tool's pairings, as `studio` does Android Studio's.
const SERVICE_NAME_PREFIX: &str = env!("CARGO_PKG_NAME");
const SERVICE_NAME_RANDOM_LEN: usize = 10;
const SERVICE_NAME_ALPHABET: &str =
    "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-";
const PASSWORD_LEN: usize = 12;
const PASSWORD_ALPHABET: &str =
    "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!@#$%^&*()-+/<>{}";

/// Service name the device advertises once it has scanned the QR code, and
/// password to pair with it.
pub struct Pairing {
    service_name: String,
    password: String,
}

impl Pairing {
    /// Generates random credentials, with a cryptographically secure
    /// generator seeded from the operating system's random number source.
    pub fn generate() -> anyhow::Result<Self> {
        let mut rng = StdRng::try_from_rng(&mut SysRng)
            .context("cannot get random numbers from the operating system")?;
        Ok(Self {
            service_name: format!(
                "{SERVICE_NAME_PREFIX}-{}",
                random_string(&mut rng, SERVICE_NAME_ALPHABET, SERVICE_NAME_RANDOM_LEN)
            ),
            password: random_string(&mut rng, PASSWORD_ALPHABET, PASSWORD_LEN),
        })
    }

    /// Name of the mDNS service the device advertises for pairing, once it
    /// has scanned the QR code.
    pub fn service_name(&self) -> &str {
        &self.service_name
    }

    pub fn password(&self) -> &str {
        &self.password
    }

    /// Contents of the QR code. Neither alphabet has characters needing
    /// escaping.
    pub fn qr_contents(&self) -> String {
        format!("WIFI:T:ADB;S:{};P:{};;", self.service_name, self.password)
    }

    /// QR code encoding [`Self::qr_contents`], with the lowest error
    /// correction level, as Android Studio does: it is only ever shown on a
    /// screen.
    pub fn qr_code(&self) -> anyhow::Result<QrCode> {
        QrCode::with_error_correction_level(self.qr_contents(), EcLevel::L)
            .context("cannot encode the QR code")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qr_contents() {
        let pairing = Pairing {
            service_name: "name".to_owned(),
            password: "password".to_owned(),
        };
        assert_eq!(pairing.qr_contents(), "WIFI:T:ADB;S:name;P:password;;");
    }
}
