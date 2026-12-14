use crate::types::Matrix;

/// Simple linear congruential generator (LCG) for deterministic pseudo‑random numbers.
#[derive(Debug, Clone, PartialEq)]
pub struct SimpleRng {
    pub state: u64,

}

impl SimpleRng {
    /// Initialise with a seed.
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// Produce the next 32‑bit random value.
    fn next_u32(&mut self) -> u32 {
        // Parameters from Numerical Recipes
        const A: u64 = 6364136223846793005;
        const C: u64 = 1;
        self.state = self.state.wrapping_mul(A).wrapping_add(C);
        (self.state >> 32) as u32
    }

    /// Produce a random usize in `[0, bound)`. `bound` must be > 0.
    pub fn next_usize(&mut self, bound: usize) -> usize {
        assert!(bound > 0, "Bound must be positive");
        (self.next_u32() as usize) % bound
    }
}

/// Approximate matrix product using uniform column/row sampling.
///
/// Given A (m×n) and B (n×p), the estimator is
///   Ĉ = (n / s) * Σ_{t=1}^{s} a_{:, i_t} * b_{i_t, :}
/// where each i_t is drawn uniformly from {0,…,n‑1}.
pub fn approx_mul(a: &Matrix, b: &Matrix, samples: usize) -> Matrix {
    assert_eq!(a.cols(), b.rows(), "Dimension mismatch for multiplication");
    let m = a.rows();
    let n = a.cols(); // also b.rows()
    let p = b.cols();

    if samples == 0 {
        return Matrix::zero(m, p);
    }

    let mut result = Matrix::zero(m, p);
    let mut rng = SimpleRng::new(0xdead_beef_dead_beef);

    for _ in 0..samples {
        let col = rng.next_usize(n);
        for i in 0..m {
            let a_val = a.get(i, col);
            for j in 0..p {
                let b_val = b.get(col, j);
                let cur = result.get(i, j);
                result.set(i, j, cur + a_val * b_val);
            }
        }
    }

    let scale = (n as f64) / (samples as f64);
    for i in 0..m {
        for j in 0..p {
            let cur = result.get(i, j);
            result.set(i, j, cur * scale);
        }
    }

    result
}