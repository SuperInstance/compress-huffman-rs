//! Self-contained compressed bytes.
//!
//! Layout, numbers big-endian: original length (4 bytes), CRC-32 of the
//! original (4 bytes), number of distinct bytes (2 bytes), that many
//! `(byte, code length)` pairs in byte order, then the canonical code bits.

use std::fmt;

use crate::canonical::{valid_lengths, CanonicalCodes};
use crate::decode::read_codes;
use crate::encode::encode;
use crate::{FrequencyTable, HuffmanTree};

/// The data is damaged, truncated or not made by [`compress`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Corrupt;

impl fmt::Display for Corrupt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "compressed data is damaged")
    }
}

impl std::error::Error for Corrupt {}

fn crc32(data: &[u8]) -> u32 {
    !data.iter().fold(!0u32, |mut crc, &b| {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xEDB8_8320 & 0u32.wrapping_sub(crc & 1));
        }
        crc
    })
}

/// Compress bytes into one self-contained buffer.
///
/// # Panics
///
/// If `data` is longer than `u32::MAX` bytes.
///
/// ```
/// use compress_huffman_rs::pack::{compress, decompress};
///
/// let packed = compress(b"abracadabra");
/// assert_eq!(decompress(&packed).unwrap(), b"abracadabra");
/// ```
pub fn compress(data: &[u8]) -> Vec<u8> {
    let len = u32::try_from(data.len()).expect("input longer than u32::MAX bytes");
    let mut out = Vec::new();
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(&crc32(data).to_be_bytes());

    let table = FrequencyTable::from_data(data);
    let Some(tree) = HuffmanTree::from_frequency_table(&table) else {
        out.extend_from_slice(&[0, 0]);
        return out;
    };
    let codes = CanonicalCodes::from_tree(&tree);
    let mut lengths = codes.lengths().to_vec();
    lengths.sort_unstable();
    lengths.dedup();
    out.extend_from_slice(&(lengths.len() as u16).to_be_bytes());
    for &(symbol, length) in &lengths {
        out.extend_from_slice(&[symbol, length]);
    }
    out.extend(encode(data, &codes).bits);
    out
}

/// Recover the bytes given to [`compress`].
///
/// The output is never more than eight times the size of the input.
pub fn decompress(packed: &[u8]) -> Result<Vec<u8>, Corrupt> {
    let header = packed.get(..10).ok_or(Corrupt)?;
    let len = u32::from_be_bytes([header[0], header[1], header[2], header[3]]) as usize;
    let count = usize::from(u16::from_be_bytes([header[8], header[9]]));
    let table = packed.get(10..10 + 2 * count).ok_or(Corrupt)?;
    let payload = &packed[10 + 2 * count..];

    let mut out = Vec::new();
    if len > 0 {
        let lengths: Vec<(u8, u8)> = table.chunks(2).map(|p| (p[0], p[1])).collect();
        // Every byte costs at least one bit.
        let bit_length = payload.len().saturating_mul(8);
        if len > bit_length || count > 256 || !valid_lengths(&lengths) {
            return Err(Corrupt);
        }
        (out, _) = read_codes(payload, bit_length, &lengths, len).ok_or(Corrupt)?;
        if out.len() != len {
            return Err(Corrupt);
        }
    }

    // Only the exact bytes `compress` would write are accepted. This also
    // checks the CRC.
    if compress(&out) != packed {
        return Err(Corrupt);
    }
    Ok(out)
}
