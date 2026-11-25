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
