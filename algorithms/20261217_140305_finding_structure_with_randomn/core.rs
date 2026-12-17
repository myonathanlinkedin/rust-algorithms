use std::f64;

#[derive(Debug, Clone, PartialEq)]
pub struct SimpleRng {
    pub state: u64,

}

impl SimpleRng {
    pub fn new(seed: u64) -> Self {
        SimpleRng { state: seed }
    }

    // Linear Congruential Generator (mod 2^64)
    fn next_u64(&mut self) -> u64 {
        // Constants from Numerical Recipes
        self.state = self
            .state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1);
        self.state
    }

    pub fn next_f64(&mut self) -> f64 {
        // Produce a float in [0,1)
        const MAX: f64 = u64::MAX as f64;
        (self.next_u64() as f64) / (MAX + 1.0)
    }
}

/// Compute the Euclidean (L2) norm of each column of matrix `a`.
/// `a` is expected to be non‑empty and rectangular.
pub fn column_norms(a: &[Vec<f64>]) -> Vec<f64> {
    let rows = a.len();
    let cols = a[0].len();
    let mut norms = vec![0.0_f64; cols];
    for j in 0..cols {
        let mut sum = 0.0_f64;
        for i in 0..rows {
            let v = a[i][j];
            sum += v * v;
        }
        norms[j] = sum.sqrt();
    }
    norms
}

/// Compute the Euclidean (L2) norm of each row of matrix `b`.
pub fn row_norms(b: &[Vec<f64>]) -> Vec<f64> {
    let rows = b.len();
    let cols = b[0].len();
    let mut norms = vec![0.0_f64; rows];
    for i in 0..rows {
        let mut sum = 0.0_f64;
        for j in 0..cols {
            let v = b[i][j];
            sum += v * v;
        }
        norms[i] = sum.sqrt();
    }
    norms
}

/// Sample `k` indices from `prob` (which must sum to 1) with replacement,
/// using the provided RNG.
pub fn sample_indices(prob: &[f64], k: usize, rng: &mut SimpleRng) -> Vec<usize> {
    let n = prob.len();
    // Build cumulative distribution
    let mut cum = vec![0.0_f64; n];
    let mut acc = 0.0_f64;
    for (i, &p) in prob.iter().enumerate() {
        acc += p;
        cum[i] = acc;
    }
    // Guard against rounding errors
    if acc == 0.0 {
        // Uniform fallback
        return (0..k).map(|_| rng.next_u64() as usize % n).collect();
    }
    let mut samples = Vec::with_capacity(k);
    for _ in 0..k {
        let r = rng.next_f64();
        // Linear search is acceptable for modest n; could be binary search for large n.
        let mut idx = 0;
        while idx < n && r > cum[idx] {
            idx += 1;
        }
        if idx == n {
            idx = n - 1;
        }
        samples.push(idx);
    }
    samples
}

/// Approximate matrix multiplication `C ≈ A * B` using random sampling.
///
/// * `a` – left matrix of size (m × n)
/// * `b` – right matrix of size (n × p)
/// * `sample_size` – number of column/row samples (larger → better accuracy)
/// * `rng` – deterministic random number generator
///
/// Returns a new matrix `c` of size (m × p). Panics if dimensions are incompatible
/// or if `sample_size` is zero.
pub fn approx_mat_mul(
    a: &[Vec<f64>],
    b: &[Vec<f64>],
    sample_size: usize,
    rng: &mut SimpleRng,
) -> Vec<Vec<f64>> {
    assert!(!a.is_empty() && !b.is_empty(), "Input matrices must be non‑empty");
    let m = a.len();
    let n = a[0].len();
    assert!(
        b.len() == n,
        "Inner dimensions must agree: A is {}×{}, B is {}×{}",
        m,
        n,
        b.len(),
        b[0].len()
    );
    let p = b[0].len();
    assert!(sample_size > 0, "sample_size must be positive");

    // Verify rectangular shape
    for row in a {
        assert!(row.len() == n, "All rows of A must have the same length");
    }
    for row in b {
        assert!(row.len() == p, "All rows of B must have the same length");
    }

    // Compute column norms of A and row norms of B
    let col_norms = column_norms(a);
    let row_norms = row_norms(b);

    // Build sampling probabilities proportional to product of norms
    let mut probs = vec![0.0_f64; n];
    let mut sum = 0.0_f64;
    for j in 0..n {
        let prod = col_norms[j] * row_norms[j];
        probs[j] = prod;
        sum += prod;
    }
    if sum == 0.0 {
        // All columns/rows are zero; uniform distribution is fine.
        for p in probs.iter_mut() {
            *p = 1.0 / (n as f64);
        }
    } else {
        for p in probs.iter_mut() {
            *p /= sum;
        }
    }

    // Sample indices with replacement
    let samples = sample_indices(&probs, sample_size, rng);

    // Initialise result matrix with zeros
    let mut c = vec![vec![0.0_f64; p]; m];

    // Accumulate contributions
    for &j in &samples {
        let pj = probs[j];
        if pj == 0.0 {
            continue; // No contribution from zero‑probability column
        }
        let factor = 1.0 / ((sample_size as f64) * pj);
        for i in 0..m {
            let a_ij = a[i][j];
            if a_ij == 0.0 {
                continue;
            }
            for k in 0..p {
                let b_jk = b[j][k];
                if b_jk == 0.0 {
                    continue;
                }
                c[i][k] += a_ij * b_jk * factor;
            }
        }
    }

    c
}

/// Compute the exact product `A * B`. Used only for testing / verification.
pub fn exact_mat_mul(a: &[Vec<f64>], b: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let m = a.len();
    let n = a[0].len();
    let p = b[0].len();
    assert!(b.len() == n, "Dimension mismatch for exact multiplication");
    let mut c = vec![vec![0.0_f64; p]; m];
    for i in 0..m {
        for k in 0..p {
            let mut sum = 0.0_f64;
            for j in 0..n {
                sum += a[i][j] * b[j][k];
            }
            c[i][k] = sum;
        }
    }
    c
}