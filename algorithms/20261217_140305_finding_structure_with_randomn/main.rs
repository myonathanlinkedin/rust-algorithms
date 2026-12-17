mod core;
use core::{approx_mat_mul, exact_mat_mul, SimpleRng};

fn max_abs_diff(a: &[Vec<f64>], b: &[Vec<f64>]) -> f64 {
    let mut max = 0.0_f64;
    for (row_a, row_b) in a.iter().zip(b.iter()) {
        for (&x, &y) in row_a.iter().zip(row_b.iter()) {
            let diff = (x - y).abs();
            if diff > max {
                max = diff;
            }
        }
    }
    max
}

fn main() {
    // Simple demonstration with deterministic RNG
    let a = vec![
        vec![1.0_f64, 2.0, 3.0],
        vec![4.0, 5.0, 6.0],
    ]; // 2×3
    let b = vec![
        vec![7.0_f64, 8.0],
        vec![9.0, 10.0],
        vec![11.0, 12.0],
    ]; // 3×2

    let mut rng = SimpleRng::new(42);
    let approx = approx_mat_mul(&a, &b, 5000, &mut rng);
    let exact = exact_mat_mul(&a, &b);
    let err = max_abs_diff(&approx, &exact);
    // With 5000 samples the error should be well below 1e-2 for this tiny matrix.
    assert!(err < 1e-2, "Approximation error too large: {}", err);
}

// -----------------------------------------------------------------------------
// Unit tests
#[cfg(test)]
mod tests {
    use super::*;
    use core::{column_norms, row_norms, SimpleRng};

    #[test]
    fn test_column_and_row_norms() {
        let a = vec![
            vec![3.0_f64, 4.0],
            vec![0.0, 0.0],
        ]; // 2×2
        let col = column_norms(&a);
        assert_eq!(col, vec![3.0_f64, 4.0_f64]);

        let b = vec![
            vec![5.0_f64, 12.0],
            vec![0.0, 0.0],
        ]; // 2×2
        let row = row_norms(&b);
        assert_eq!(row, vec![13.0_f64, 0.0_f64]);
    }

    #[test]
    fn test_exact_mat_mul() {
        let a = vec![
            vec![1.0_f64, 2.0],
            vec![3.0, 4.0],
        ]; // 2×2
        let b = vec![
            vec![5.0_f64, 6.0],
            vec![7.0, 8.0],
        ]; // 2×2
        let c = exact_mat_mul(&a, &b);
        let expected = vec![
            vec![19.0_f64, 22.0],
            vec![43.0, 50.0],
        ];
        assert_eq!(c, expected);
    }

    #[test]
    fn test_approx_mat_mul_accuracy() {
        let a = vec![
            vec![1.0_f64, 2.0, 3.0],
            vec![4.0, 5.0, 6.0],
        ]; // 2×3
        let b = vec![
            vec![7.0_f64, 8.0],
            vec![9.0, 10.0],
            vec![11.0, 12.0],
        ]; // 3×2
        let exact = exact_mat_mul(&a, &b);
        let mut rng = SimpleRng::new(12345);
        let approx = approx_mat_mul(&a, &b, 2000, &mut rng);
        let err = max_abs_diff(&exact, &approx);
        // For this small matrix, 2000 samples give error < 0.05 with high probability.
        assert!(err < 0.05, "Error {} exceeds tolerance", err);
    }

    #[test]
    #[should_panic(expected = "sample_size must be positive")]
    fn test_zero_sample_size() {
        let a = vec![vec![1.0_f64]];
        let b = vec![vec![2.0_f64]];
        let mut rng = SimpleRng::new(0);
        approx_mat_mul(&a, &b, 0, &mut rng);
    }

    #[test]
    #[should_panic(expected = "Inner dimensions must agree")]
    fn test_dimension_mismatch() {
        let a = vec![vec![1.0_f64, 2.0]];
        let b = vec![vec![3.0_f64]];
        let mut rng = SimpleRng::new(0);
        approx_mat_mul(&a, &b, 10, &mut rng);
    }

    #[test]
    fn test_zero_matrix() {
        let a = vec![
            vec![0.0_f64, 0.0],
            vec![0.0, 0.0],
        ];
        let b = vec![
            vec![0.0_f64, 0.0],
            vec![0.0, 0.0],
        ];
        let mut rng = SimpleRng::new(999);
        let approx = approx_mat_mul(&a, &b, 10, &mut rng);
        let expected = vec![
            vec![0.0_f64, 0.0],
            vec![0.0, 0.0],
        ];
        assert_eq!(approx, expected);
    }
}