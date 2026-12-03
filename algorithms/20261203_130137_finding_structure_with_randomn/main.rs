mod types;
mod engine;

use types::Matrix;
use engine::approximate_matrix_multiply;

fn main() {
    let a = Matrix::new(2, 2, vec![vec![1.0, 2.0], vec![3.0, 4.0]]);
    let b = Matrix::new(2, 2, vec![vec![5.0, 6.0], vec![7.0, 8.0]]);
    let exact = a.mul(&b);
    let approx = approximate_matrix_multiply(&a, &b, 10, 42);
    println!("Exact: {:?}", exact);
    println!("Approx: {:?}", approx);

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_exact_multiplication() {
            let a = Matrix::new(2, 2, vec![vec![1.0, 2.0], vec![3.0, 4.0]]);
            let b = Matrix::new(2, 2, vec![vec![5.0, 6.0], vec![7.0, 8.0]]);
            let expected = Matrix::new(2, 2, vec![vec![19.0, 22.0], vec![43.0, 50.0]]);
            assert_eq!(a.mul(&b), expected);
        }

        #[test]
        fn test_approximate_multiplication_consistency() {
            let a = Matrix::new(2, 2, vec![vec![1.0, 2.0], vec![3.0, 4.0]]);
            let b = Matrix::new(2, 2, vec![vec![5.0, 6.0], vec![7.0, 8.0]]);
            let approx1 = approximate_matrix_multiply(&a, &b, 5, 123);
            let approx2 = approximate_matrix_multiply(&a, &b, 5, 123);
            assert_eq!(approx1, approx2);
        }

        #[test]
        fn test_approximate_multiplication_accuracy() {
            let a = Matrix::new(2, 2, vec![vec![1.0, 2.0], vec![3.0, 4.0]]);
            let b = Matrix::new(2, 2, vec![vec![5.0, 6.0], vec![7.0, 8.0]]);
            let exact = a.mul(&b);
            let approx = approximate_matrix_multiply(&a, &b, 1000, 42);
            for i in 0..exact.rows {
                for j in 0..exact.cols {
                    let diff = (exact.data[i][j] - approx.data[i][j]).abs();
                    assert!(diff < 0.1, "diff {} > 0.1", diff);
                }
            }
        }

        #[test]
        fn test_zero_sample_size() {
            let a = Matrix::new(2, 2, vec![vec![1.0, 2.0], vec![3.0, 4.0]]);
            let b = Matrix::new(2, 2, vec![vec![5.0, 6.0], vec![7.0, 8.0]]);
            let result = std::panic::catch_unwind(|| approximate_matrix_multiply(&a, &b, 0, 42));
            assert!(result.is_err());
        }
    }
}