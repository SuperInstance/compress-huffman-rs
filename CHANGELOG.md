## 0.2.1

- Licence: MIT, everywhere and only MIT.
- Visitor-facing README: install, latest release, version history.

# Changelog

## 0.2.0

The same counts can now give different codes from the ones 0.1.0 gave, so keep
0.1.0 data together with its tree or code lengths.

Fixed:
- Tree building depended on hash map order. Two trees from the same counts could differ, and data encoded with one did not decode with the other.
- A tree with one symbol could decode to byte 0, which was never in the input.
- `decode` returned a shortened result when bytes were missing. It now returns `None`.
- `decode_canonical` panicked on some bad code lengths and accepted others.
- Codes over 57 bits were packed wrongly.

Changed:
- `CanonicalCodes::from_lengths` panics on lengths that are not a prefix code. It used to build a wrong one.

Added:
- `pack::compress` and `pack::decompress`.
