//! Checks against slow, obvious versions of the same thing.

use compress_huffman_rs::{canonical, decode, encode, frequency::FrequencyTable, tree};
use std::panic::catch_unwind;

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

/// Fewest bits any prefix code can use, by trying every set of code lengths.
fn best_bits(counts: &[usize]) -> usize {
    fn go(counts: &[usize], space: u64, bits: usize, best: &mut usize) {
        let Some((&c, rest)) = counts.split_first() else {
            *best = (*best).min(bits);
            return;
        };
        for len in 1..=7u32 {
            let need = 128 >> len;
            if need <= space {
                go(rest, space - need, bits + c * len as usize, best);
            }
        }
    }
    let mut best = usize::MAX;
    go(counts, 128, 0, &mut best);
    best
}

#[test]
fn round_trips_and_is_optimal() {
    let mut r = Rng(5);
    for _ in 0..400 {
        let symbols = 1 + r.below(6) as usize;
        let mut data: Vec<u8> = (0..symbols as u8).collect();
        for _ in 0..r.below(60) {
            data.push(r.below(1 + r.0 % symbols as u64) as u8);
        }
        let ft = FrequencyTable::from_data(&data);
        let t = tree::HuffmanTree::from_frequency_table(&ft).unwrap();
        let codes = canonical::CanonicalCodes::from_tree(&t);
        let enc = encode::encode(&data, &codes);
        let got = decode::decode_canonical(&enc.bits, enc.bit_length, codes.lengths());
        assert_eq!(got.as_deref(), Some(&data[..]));
        let counts: Vec<usize> = (0..symbols as u8)
            .map(|s| data.iter().filter(|&&b| b == s).count())
            .collect();
        assert_eq!(enc.bit_length, best_bits(&counts), "{counts:?}");
    }
}

#[test]
fn the_same_counts_always_give_the_same_codes() {
    let data: Vec<u8> = (0..=255).collect();
    let codes = || {
        let ft = FrequencyTable::from_data(&data[..7]);
        canonical::tree_codes(&tree::HuffmanTree::from_frequency_table(&ft).unwrap())
    };
    let first = codes();
    for _ in 0..50 {
        assert_eq!(codes(), first);
    }
}

#[test]
fn a_one_symbol_tree_decodes_nothing_else() {
    let ft = FrequencyTable::from_data(b"aaaa");
    let t = tree::HuffmanTree::from_frequency_table(&ft).unwrap();
    for bits in [0x00u8, 0xF0, 0x50] {
        let got = decode::decode(&[bits], 4, &t).unwrap();
        assert_eq!(got, b"aaaa");
    }
}

#[test]
fn missing_bytes_are_an_error() {
    let ft = FrequencyTable::from_data(b"abababab");
    let t = tree::HuffmanTree::from_frequency_table(&ft).unwrap();
    assert_eq!(decode::decode(&[0x55], 16, &t), None);
    assert_eq!(decode::decode(&[], 8, &t), None);
}

#[test]
fn unused_codes_are_an_error() {
    // Codes are 00 and 01, so a stream starting with 1 means nothing.
    let got = decode::decode_canonical(&[0b1100_0000], 2, &[(b'a', 2), (b'b', 2)]);
    assert_eq!(got, None);
}

#[test]
fn bad_code_lengths_give_none() {
    let cases: [&[(u8, u8)]; 5] = [
        &[(1, 1), (2, 1), (3, 1)],
        &[(1, 0), (2, 0)],
        &[(1, 1), (2, 200)],
        &[(1, 1), (2, 1), (3, 70)],
        &[(1, 0)],
    ];
    for lengths in cases {
        let got = catch_unwind(|| decode::decode_canonical(&[0xAA], 8, lengths));
        assert_eq!(got.ok(), Some(None), "{lengths:?}");
    }
}

#[test]
fn long_codes_survive_packing() {
    // Lengths 1, 2, ... 63, 64, 64 fill the code space exactly.
    let mut lengths: Vec<(u8, u8)> = (1..=64).map(|l| (l, l)).collect();
    lengths.push((65, 64));
    let codes = canonical::CanonicalCodes::from_lengths(&lengths);
    let data = [3u8, 65, 1, 64, 60, 2, 65];
    let enc = encode::encode(&data, &codes);
    let got = decode::decode_canonical(&enc.bits, enc.bit_length, &lengths);
    assert_eq!(got.as_deref(), Some(&data[..]));
}

#[test]
fn pack_round_trips() {
    use compress_huffman_rs::pack::{compress, decompress};
    let mut r = Rng(6);
    let random: Vec<u8> = (0..20_000).map(|_| r.below(256) as u8).collect();
    let every: Vec<u8> = (0..=255).collect();
    let mut inputs = vec![vec![], vec![0], vec![9], vec![0; 999], vec![7; 1000]];
    inputs.extend([random, every]);
    for _ in 0..2000 {
        let spread = 1 + r.below(256);
        inputs.push((0..r.below(80)).map(|_| r.below(spread) as u8).collect());
    }
    for data in inputs {
        assert_eq!(decompress(&compress(&data)).as_ref(), Ok(&data));
    }
}

#[test]
fn pack_refuses_all_small_damage() {
    use compress_huffman_rs::pack::{compress, decompress};
    for data in [&b""[..], b"a", b"aaaaaaaaaaaa", b"abracadabra, abracadabra"] {
        let good = compress(data);
        for i in 0..good.len() * 8 {
            let mut bad = good.clone();
            bad[i / 8] ^= 1 << (i % 8);
            assert!(decompress(&bad).is_err(), "bit {i} of {data:?}");
        }
        for cut in 0..good.len() {
            assert!(decompress(&good[..cut]).is_err());
        }
        let mut longer = good.clone();
        longer.push(0);
        assert!(decompress(&longer).is_err());
    }
}

#[test]
fn pack_survives_random_and_hostile_bytes() {
    use compress_huffman_rs::pack::decompress;
    let mut r = Rng(7);
    for _ in 0..50_000 {
        let mut data: Vec<u8> = (0..r.below(30)).map(|_| r.below(256) as u8).collect();
        if data.len() >= 10 && r.below(2) == 0 {
            data[..3].fill(0);
            data[8] = 0;
            data[9] %= 8;
        }
        assert!(decompress(&data).is_err());
    }
    assert!(decompress(&[0xFF; 64]).is_err());
}
