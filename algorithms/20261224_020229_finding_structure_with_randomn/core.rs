pub mod core {
    /// Simple Xorshift64* pseudo‑random number generator.
    #[derive(Debug, Clone)]
    pub struct XorShift64 {
        pub state: u64,

    }

    impl XorShift64 {
        /// Creates a new generator with the given non‑zero seed.
        pub fn new(seed: u64) -> Self {
            assert!(seed != 0, "Seed must be non‑zero");
            Self { state: seed }
        }

        /// Returns the next random `u64`.
        #[inline]
        fn next_u64(&mut self) -> u64 {
            // Xorshift64* algorithm
            let mut x = self.state;
            x ^= x >> 12;
            x ^= x << 25;
            x ^= x >> 27;
            self.state = x;
            x.wrapping_mul(0x2545F4914F6CDD1D)
        }

        /// Returns a random `f64` in the half‑open interval `[0, 1)`.
        #[inline]
        pub fn next_f64(&mut self) -> f64 {
            const MAX: f64 = u64::MAX as f64;
            (self.next_u64() as f64) / (MAX + 1.0)
        }
    }

    /// Generates a matrix with independent standard normal entries
    /// using the Box‑Muller transform.
    pub fn random_normal_matrix(rows: usize, cols: usize, rng: &mut XorShift64) -> Vec<Vec<f64>> {
        let mut mat = vec![vec![0.0; cols]; rows];
        for i in 0..rows {
            for j in 0..cols {
                // Box‑Muller: generate two normals at a time
                let u1 = rng.next_f64();
                let u2 = rng.next_f64();
                let r = (-2.0 * u1.ln()).sqrt();
                let theta = 2.0 * std::f64::consts::PI * u2;
                mat[i][j] = r * theta.cos(); // one normal; the other could be stored elsewhere
            }
        }
        mat
    }

    /// Matrix multiplication `C = A * B`.
    /// `A` is `m x k`, `B` is `k x n`. Returns `m x n`.
    pub fn mat_mul(A: &[Vec<f64>], B: &[Vec<f64>]) -> Vec<Vec<f64>> {
        let m = A.len();
        let k = if m > 0 { A[0].len() } else { 0 };
        let n = if !B.is_empty() { B[0].len() } else { 0 };
        assert!(k == B.len(), "Inner dimensions must agree");

        let mut C = vec![vec![0.0; n]; m];
        for i in 0..m {
            for p in 0..k {
                let a_ip = A[i][p];
                for j in 0..n {
                    C[i][j] += a_ip * B[p][j];
                }
            }
        }
        C
    }

    /// Returns the transpose of `A`.
    pub fn transpose(A: &[Vec<f64>]) -> Vec<Vec<f64>> {
        if A.is_empty() {
            return Vec::new();
        }
        let rows = A.len();
        let cols = A[0].len();
        let mut T = vec![vec![0.0; rows]; cols];
        for i in 0..rows {
            for j in 0..cols {
                T[j][i] = A[i][j];
            }
        }
        T
    }

    /// Computes the dot product of two vectors of equal length.
    #[inline]
    pub fn dot(u: &[f64], v: &[f64]) -> f64 {
        assert!(u.len() == v.len(), "Vector lengths must match");
        u.iter().zip(v.iter()).map(|(a, b)| a * b).sum()
    }

    /// Euclidean norm of a vector.
    #[inline]
    pub fn norm(v: &[f64]) -> f64 {
        dot(v, v).sqrt()
    }

    /// Subtracts `scale * v` from `u` in‑place.
    #[inline]
    pub fn axpy_sub(u: &mut [f64], scale: f64, v: &[f64]) {
        assert!(u.len() == v.len(), "Lengths must match");
        for (ui, vi) in u.iter_mut().zip(v.iter()) {
            *ui -= scale * vi;
        }
    }

    /// Classical Gram–Schmidt orthonormalization.
    /// Input `V` is a matrix whose columns are the vectors to orthonormalize
    /// (represented as a `Vec<Vec<f64>>` where each inner `Vec` is a column).
    /// Returns a matrix `Q` with orthonormal columns.
    pub fn gram_schmidt(V: &[Vec<f64>]) -> Vec<Vec<f64>> {
        let m = if V.is_empty() { 0 } else { V[0].len() };
        let n = V.len();
        let mut Q: Vec<Vec<f64>> = vec![vec![0.0; m]; n];

        for i in 0..n {
            // Start with a copy of the i‑th column of V
            let mut q = V[i].clone();

            // Subtract projections onto previous q's
            for j in 0..i {
                let r = dot(&Q[j], &V[i]);
                axpy_sub(&mut q, r, &Q[j]);
            }

            let r_norm = norm(&q);
            assert!(r_norm > 1e-12, "Linearly dependent columns encountered");
            for val in q.iter_mut() {
                *val /= r_norm;
            }
            Q[i] = q;
        }
        Q
    }

    /// Computes the Frobenius norm of a matrix.
    pub fn frobenius_norm(A: &[Vec<f64>]) -> f64 {
        A.iter()
            .flat_map(|row| row.iter())
            .map(|x| x * x)
            .sum::<f64>()
            .sqrt()
    }

    /// Constructs an approximate orthonormal basis for the range of `A`
    /// using a randomized range finder.
    ///
    /// * `A` – Input matrix of size `m x n`.
    /// * `rank` – Desired target rank `k`.
    /// * `oversample` – Additional columns `p` (typically 5‑10) to improve accuracy.
    ///
    /// Returns a matrix `Q` of size `m x (k+p)` with orthonormal columns.
    pub fn randomized_range_finder(
        A: &[Vec<f64>],
        rank: usize,
        oversample: usize,
        rng: &mut XorShift64,
    ) -> Vec<Vec<f64>> {
        let m = A.len();
        let n = if m > 0 { A[0].len() } else { 0 };
        let l = rank + oversample;
        assert!(l <= n, "Target dimension exceeds input width");

        // Ω ∈ ℝ^{n×l}
        let omega = random_normal_matrix(n, l, rng);
        // Y = A * Ω ∈ ℝ^{m×l}
        let Y = mat_mul(A, &omega);
        // Orthonormalize columns of Y
        // Convert Y (row‑major) to column‑major for Gram‑Schmidt
        let Y_cols = {
            let mut cols = vec![vec![0.0; m]; l];
            for i in 0..m {
                for j in 0..l {
                    cols[j][i] = Y[i][j];
                }
            }
            cols
        };
        let Q_cols = gram_schmidt(&Y_cols);
        // Convert back to row‑major matrix
        let mut Q = vec![vec![0.0; l]; m];
        for j in 0..l {
            for i in 0..m {
                Q[i][j] = Q_cols[j][i];
            }
        }
        Q
    }

    /// Projects `A` onto the subspace spanned by columns of `Q`.
    /// Returns `Q * (Qᵀ * A)`.
    pub fn project_onto_subspace(Q: &[Vec<f64>], A: &[Vec<f64>]) -> Vec<Vec<f64>> {
        // Compute B = Qᵀ * A
        let QT = transpose(Q);
        let B = mat_mul(&QT, A);
        // Return Q * B
        mat_mul(Q, &B)
    }
}