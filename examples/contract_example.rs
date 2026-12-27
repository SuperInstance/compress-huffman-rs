// Compile-verified copy of the CONTRACT.md example.
fn main() {
    use compress_huffman_rs::{canonical, decode, encode, frequency, tree};
    let data = b"hello huffman";
    let freq = frequency::FrequencyTable::from_data(data);
    let htree = tree::HuffmanTree::from_frequency_table(&freq).unwrap();
    let codes = canonical::tree_codes(&htree);
    let enc = encode::encode_with_map(data, &codes);
    assert_eq!(
        decode::decode(&enc.bits, enc.bit_length, &htree).unwrap(),
        data
    );
}
