pub struct TangraCompressor;

impl TangraCompressor {
    /// Compress a slice of f32 activations into a byte vector.
    /// The format is:
    /// [min (4 bytes), max (4 bytes), quantized values (1 byte each)].
    pub fn compress(activations: &[f32]) -> Vec<u8> {
        let mut min = f32::INFINITY;
        let mut max = f32::NEG_INFINITY;
        for &x in activations {
            if x < min { min = x; }
            if x > max { max = x; }
        }
        let mut output = Vec::with_capacity(8 + activations.len());
        output.extend_from_slice(&min.to_le_bytes());
        output.extend_from_slice(&max.to_le_bytes());
        if (max - min).abs() < std::f32::EPSILON {
            // All values are identical; encode zeros.
            output.resize(8 + activations.len(), 0);
        } else {
            for &x in activations {
                let q = ((x - min) / (max - min) * 255.0).round() as u8;
                output.push(q);
            }
        }
        output
    }

    /// Decompress a byte slice produced by `compress` back into a vector of f32.
    pub fn decompress(data: &[u8]) -> Vec<f32> {
        assert!(data.len() >= 8, "Compressed data too short");
        let min = f32::from_le_bytes([data[0], data[1], data[2], data[3]]);
        let max = f32::from_le_bytes([data[4], data[5], data[6], data[7]]);
        let len = data.len() - 8;
        let mut activations = Vec::with_capacity(len);
        if (max - min).abs() < std::f32::EPSILON {
            for _ in 0..len {
                activations.push(min);
            }
        } else {
            for &q in &data[8..] {
                let x = min + (q as f32 / 255.0) * (max - min);
                activations.push(x);
            }
        }
        activations
    }
}