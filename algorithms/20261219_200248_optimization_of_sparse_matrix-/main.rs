use std::sync::Arc;
use std::thread;

mod core;
use core::SparseMatrixCSR;

fn main() {
    // Example usage: multiply a 3x3 identity matrix by a vector.
    let identity = SparseMatrixCSR::new(
        vec![1.0, 1.0, 1.0],
        vec![0, 1, 2],
        vec![0, 1, 2, 3],
        3,
        3,
    );
    let vec = vec![1.0, 2.0, 3.0];
    let result = identity.mul_vec_parallel(&vec);
    println!("Result: {:?}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity_matrix(n: usize) -> SparseMatrixCSR {
        let values = vec![1.0; n];
        let col_indices = (0..n).collect();
        let mut row_ptr = Vec::with_capacity(n + 1);
        for i in 0..=n {
            row_ptr.push(i);
        }
        SparseMatrixCSR::new(values, col_indices, row_ptr, n, n)
    }

    fn zero_matrix(rows: usize, cols: usize) -> SparseMatrixCSR {
        SparseMatrixCSR::new(vec![], vec![], vec![0; rows + 1], rows, cols)
    }

    #[test]
    fn test_identity() {
        let mat = identity_matrix(3);
        let vec = vec![1.0, 2.0, 3.0];
        let expected = vec![1.0, 2.0, 3.0];
        assert_eq!(mat.mul_vec_seq(&vec), expected);
        assert_eq!(mat.mul_vec_parallel(&vec), expected);
    }

    #[test]
    fn test_zero() {
        let mat = zero_matrix(2, 3);
        let vec = vec![4.0, 5.0, 6.0];
        let expected = vec![0.0, 0.0];
        assert_eq!(mat.mul_vec_seq(&vec), expected);
        assert_eq!(mat.mul_vec_parallel(&vec), expected);
    }

    #[test]
    fn test_small_random() {
        // 4x4 matrix with some non-zero entries
        let mat = SparseMatrixCSR::new(
            vec![1.0, 2.0, 3.0, 4.0, 5.0],
            vec![0, 2, 1, 3, 2],
            vec![0, 2, 3, 4, 5],
            4,
            4,
        );
        let vec = vec![1.0, 2.0, 3.0, 4.0];
        let expected = vec![1.0 * 1.0 + 2.0 * 3.0, 3.0 * 2.0, 4.0 * 4.0 + 5.0 * 3.0, 0.0];
        assert_eq!(mat.mul_vec_seq(&vec), expected);
        assert_eq!(mat.mul_vec_parallel(&vec), expected);
    }

    #[test]
    fn test_seq_vs_parallel() {
        let mat = identity_matrix(10);
        let vec = (0..10).map(|x| x as f64).collect::<Vec<_>>();
        assert_eq!(mat.mul_vec_seq(&vec), mat.mul_vec_parallel(&vec));
    }

    #[test]
    #[should_panic(expected = "Vector length must match matrix columns")]
    fn test_mismatched_vector() {
        let mat = identity_matrix(3);
        let vec = vec![1.0, 2.0]; // wrong length
        let _ = mat.mul_vec_seq(&vec);
    }

    #[test]
    fn test_empty_matrix() {
        let mat = SparseMatrixCSR::new(vec![], vec![], vec![0], 0, 0);
        let vec: Vec<f64> = vec![];
        let expected: Vec<f64> = vec![];
        assert_eq!(mat.mul_vec_seq(&vec), expected);
        assert_eq!(mat.mul_vec_parallel(&vec), expected);
    }
}