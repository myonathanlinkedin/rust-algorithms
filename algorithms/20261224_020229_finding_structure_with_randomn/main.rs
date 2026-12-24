mod core;
use core::core::*;

fn main() {
    // Simple sanity check using a deterministic seed
    let mut rng = XorShift64::new(0xDEADBEEFCAFEBABE);
    let a = vec![
        vec![1.0, 2.0, 3.0, 4.0],
        vec![5.0, 6.0, 7.0, 8.0],
        vec![9.0, 10.0, 11.0, 12.0],
        vec![13.0, 14.0, 15.0, 16.0],
    ];
    let q = randomized_range_finder(&a, 2, 2, &mut rng);
    // Verify orthonormality: Qᵀ Q ≈ I
    let qt = transpose(&q);
    let identity = mat_mul(&qt, &q);
    for i in 0..identity.len() {
        for j in 0..identity[i].len() {
            let expected = if i == j { 1.0 } else { 0.0 };
            assert!(
                (identity[i][j] - expected).abs() < 1e-8,
                "Orthonormality check failed at ({}, {}): {} vs {}",
                i,
                j,
                identity[i][j],
                expected
            );
        }
    }

    // Projection error should be modest for this full‑rank example
    let proj = project_onto_subspace(&q, &a);
    let diff_norm = frobenius_norm(&{
        let mut diff = a.clone();
        for i in 0..diff.len() {
            for j in 0..diff[0].len() {
                diff[i][j] -= proj[i][j];
            }
        }
        diff
    });
    // Since we kept all 4 columns (rank+oversample = 4), error must be ~0
    assert!(
        diff_norm < 1e-8,
        "Projection error too large: {}",
        diff_norm
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_randomized_range_finder_orthonormality() {
        let mut rng = XorShift64::new(123456789);
        let a = vec![
            vec![3.0, 1.0, 2.0],
            vec![2.0, 6.0, 5.0],
            vec![0.0, 7.0, 4.0],
        ];
        let q = randomized_range_finder(&a, 1, 2, &mut rng);
        let qt = transpose(&q);
        let id = mat_mul(&qt, &q);
        for i in 0..id.len() {
            for j in 0..id[i].len() {
                let expected = if i == j { 1.0 } else { 0.0 };
                assert!(
                    (id[i][j] - expected).abs() < 1e-8,
                    "QᵀQ not identity at ({}, {}): {}",
                    i,
                    j,
                    id[i][j]
                );
            }
        }
    }

    #[test]
    fn test_projection_error_decreases_with_rank() {
        let mut rng = XorShift64::new(987654321);
        // Rank‑2 matrix (outer product)
        let u = vec![1.0, 2.0, 3.0];
        let v = vec![4.0, 5.0, 6.0];
        let mut a = vec![vec![0.0; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                a[i][j] = u[i] * v[j];
            }
        }

        // Low rank approximation with rank=1 (should be exact because matrix is rank‑1)
        let q = randomized_range_finder(&a, 1, 2, &mut rng);
        let proj = project_onto_subspace(&q, &a);
        let diff_norm = frobenius_norm(&{
            let mut diff = a.clone();
            for i in 0..diff.len() {
                for j in 0..diff[0].len() {
                    diff[i][j] -= proj[i][j];
                }
            }
            diff
        });
        assert!(
            diff_norm < 1e-8,
            "Projection error for rank‑1 matrix too large: {}",
            diff_norm
        );
    }

    #[test]
    fn test_frobenius_norm_properties() {
        let a = vec![
            vec![1.0, -2.0],
            vec![3.0, 4.0],
        ];
        let norm = frobenius_norm(&a);
        let expected = (1.0_f64.powi(2) + (-2.0_f64).powi(2) + 3.0_f64.powi(2) + 4.0_f64.powi(2)).sqrt();
        assert!((norm - expected).abs() < 1e-12);
    }
}