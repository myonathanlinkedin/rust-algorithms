mod types;
mod engine;

use types::Matrix;
use engine::{approx_mul, SimpleRng};

fn main() {
    // Small deterministic matrices for testing.
    let a = Matrix {
        data: vec![
            vec![1.0, 2.0, 3.0, 4.0],
            vec![5.0, 6.0, 7.0, 8.0],
            vec![9.0, 10.0, 11.0, 12.0],
        ],
    };
    let b = Matrix {
        data: vec![
            vec![1.0, 2.0],
            vec![3.0, 4.0],
            vec![5.0, 6.0],
            vec![7.0, 8.0],
        ],
    };

    // Exact product for reference.
    let exact = a.exact_mul(&b);

    // Approximate product with many samples – should be close.
    let approx = approx_mul(&a, &b, 5000);
    let tolerance = 0.2_f64;
    for i in 0..exact.rows() {
        for j in 0..exact.cols() {
            let diff = (approx.get(i, j) - exact.get(i, j)).abs();
            assert!(
                diff <= tolerance,
                "Entry ({},{}) differs by {} which exceeds tolerance {}",
                i,
                j,
                diff,
                tolerance
            );
        }
    }

    // Edge case: zero samples yields a zero matrix.
    let zero_approx = approx_mul(&a, &b, 0);
    for i in 0..zero_approx.rows() {
        for j in 0..zero_approx.cols() {
            assert!(
                zero_approx.get(i, j).abs() < 1e-12,
                "Zero‑sample approximation not zero at ({},{})",
                i,
                j
            );
        }
    }

    // Deterministic single‑sample test.
    // With the fixed seed, the first sampled column index is known.
    let mut rng = SimpleRng::new(0xdead_beef_dead_beef);
    let sampled_col = rng.next_usize(a.cols()); // should be the same as used inside approx_mul
    let single = approx_mul(&a, &b, 1);
    let mut expected = Matrix::zero(a.rows(), b.cols());
    let scale = a.cols() as f64; // n / s = n / 1 = n
    for i in 0..a.rows() {
        let a_val = a.get(i, sampled_col);
        for j in 0..b.cols() {
            let b_val = b.get(sampled_col, j);
            expected.set(i, j, a_val * b_val * scale);
        }
    }
    for i in 0..expected.rows() {
        for j in 0..expected.cols() {
            let diff = (single.get(i, j) - expected.get(i, j)).abs();
            assert!(
                diff < 1e-12,
                "Single‑sample mismatch at ({},{}): diff {}",
                i,
                j,
                diff
            );
        }
    }

    println!("All deterministic and probabilistic tests passed.");
}