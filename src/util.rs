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

//! Helpers not specific to this tool.

use rand::Rng;
use rand::distr::SampleString;
use rand::distr::slice::Choose;

/// String of `len` characters drawn uniformly from `alphabet`.
///
/// # Panics
///
/// If `alphabet` is empty.
pub fn random_string<R: Rng + ?Sized>(rng: &mut R, alphabet: &str, len: usize) -> String {
    let alphabet: Vec<char> = alphabet.chars().collect();
    Choose::new(&alphabet)
        .expect("alphabet is not empty")
        .sample_string(rng, len)
}
