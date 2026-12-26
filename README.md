# compress-huffman-rs\n\nHuffman coding compression library in Rust.\n\n## Features\n\n- Frequency table construction and entropy computation\n- Huffman tree building\n- Canonical Huffman code generation\n- Bit-level encode/decode\n- Pure Rust, no external dependencies\n\n## Usage\n\n```rust\nuse compress_huffman_rs::{encode, decode, frequency, tree, canonical};\n\nlet data = b"hello huffman";\nlet freq = frequency::FrequencyTable::from_data(data);\nlet htree = tree::HuffmanTree::from_frequency_table(&freq).unwrap();\nlet codes = canonical::tree_codes(&htree);\nlet encoded = encode::encode_with_map(data, &codes);\nlet decoded = decode::decode(&encoded.bits, encoded.bit_length, &htree).unwrap();\nassert_eq!(data.as_slice(), decoded.as_slice());\n```\n\n## Compress to bytes

```rust
use compress_huffman_rs::pack::{compress, decompress};

let packed = compress(b"hello huffman");
assert_eq!(decompress(&packed).unwrap(), b"hello huffman");
```

## Good to know

- `decode` and `decode_canonical` have no checksum. A changed bit usually gives other bytes, not an error. Use `pack` if that matters.
- The packed form has a 10-byte header and 2 bytes per distinct byte value. Short inputs grow.
- The CRC-32 catches accidents, not someone who means harm.
- Huffman spends at least one bit per byte, so a run of one byte only shrinks to an eighth.

## License\n\nMIT OR Apache-2.0

## Install

```bash
cargo add compress-huffman-rs@0.2.1
```

**Latest release:** [0.2.1](https://docs.rs/compress-huffman-rs/0.2.1) · [source](https://github.com/SuperInstance/compress-huffman-rs) · [changelog](https://github.com/SuperInstance/compress-huffman-rs/blob/main/CHANGELOG.md)

## Version history

| Version | Released | What changed |
|---|---|---|
| 0.2.1 | 2026-12-25 | Licence: MIT, everywhere and only MIT. Visitor-facing README. |
| 0.1.0 | 2026-06-07 | See the changelog. |
