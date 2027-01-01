mod core;
use core::TangraCompressor;

fn main() {
    test_round_trip();
    test_zero_range();
    test_small_vector();
    println!("All tests passed.");
}

fn test_round_trip() {
    let activations = vec![0.0f32, 0.5, 1.0, -0.5, 2.0, 3.5];
    let compressed = TangraCompressor::compress(&activations);
    let decompressed = TangraCompressor::decompress(&compressed);
    assert_eq!(activations.len(), decompressed.len());
    for (a, d) in activations.iter().zip(decompressed.iter()) {
        let diff = (a - d).abs();
        assert!(diff <= 0.01, "diff {} > 0.01", diff);
    }
}

fn test_zero_range() {
    let activations = vec![1.0f32; 10];
    let compressed = TangraCompressor::compress(&activations);
    let decompressed = TangraCompressor::decompress(&compressed);
    assert_eq!(activations, decompressed);
}

fn test_small_vector() {
    let activations = vec![42.0f32];
    let compressed = TangraCompressor::compress(&activations);
    let decompressed = TangraCompressor::decompress(&compressed);
    assert_eq!(activations, decompressed);
}