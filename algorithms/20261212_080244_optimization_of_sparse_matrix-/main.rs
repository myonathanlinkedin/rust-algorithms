mod core;

use core::CsrMatrix;
use std::panic;

fn main() {
    test_zero_matrix();
    test_small_matrix();
    test_random_matrix();
    test_mismatched_vector();
    println!("All tests passed.");
}

fn test_zero_matrix() {
    let matrix = CsrMatrix::new(3, 3, Vec::new(), Vec::new(), vec![0, 0, 0, 0]);
    let x = vec![1.0, 2.0, 3.0];
    let y = matrix.spmv(&x);
    assert_eq!(y, vec![0.0, 0.0, 0.0]);
}

fn test_small_matrix() {
    // Matrix:
    // [1 0 2]
    // [0 3 0]
    // [4 0 5]
    let triplets = vec![(0,0,1.0),(0,2,2.0),(1,1,3.0),(2,0,4.0),(2,2,5.0)];
    let matrix = CsrMatrix::from_triplets(&triplets, 3, 3);
    let x = vec![1.0, 2.0, 3.0];
    let y = matrix.spmv(&x);
    let expected = vec![1.0*1.0 + 2.0*3.0, 3.0*2.0, 4.0*1.0 + 5.0*3.0];
    assert_eq!(y, expected);
}

fn test_random_matrix() {
    let mut triplets = Vec::new();
    let rows = 10;
    let cols = 10;
    for r in 0..rows {
        for c in 0..cols {
            if (r + c) % 3 == 0 {
                triplets.push((r, c, (r + c) as f64));
            }
        }
    }
    let matrix = CsrMatrix::from_triplets(&triplets, rows, cols);
    let x: Vec<f64> = (0..cols).map(|i| i as f64).collect();
    let y = matrix.spmv(&x);
    let mut expected = vec![0.0; rows];
    for &(r, c, v) in &triplets {
        expected[r] += v * x[c];
    }
    assert_eq!(y, expected);
}

fn test_mismatched_vector() {
    let matrix = CsrMatrix::new(2, 3, vec![1.0], vec![0], vec![0,1,1]);
    let x = vec![1.0, 2.0]; // wrong length
    let result = panic::catch_unwind(|| matrix.spmv(&x));
    assert!(result.is_err());
}