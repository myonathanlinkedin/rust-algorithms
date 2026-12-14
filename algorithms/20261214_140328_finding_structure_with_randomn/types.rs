#[derive(Debug, Clone, PartialEq)]
pub struct Matrix {
    pub data: Vec<Vec<f64>>,

}

impl Matrix {
    /// Create a matrix filled with `fill` value.
    pub fn new(rows: usize, cols: usize, fill: f64) -> Self {
        let data = vec![vec![fill; cols]; rows];
        Self { data }
    }

    /// Create a zero matrix.
    pub fn zero(rows: usize, cols: usize) -> Self {
        Self::new(rows, cols, 0.0)
    }

    /// Number of rows.
    pub fn rows(&self) -> usize {
        self.data.len()
    }

    /// Number of columns.
    pub fn cols(&self) -> usize {
        if self.data.is_empty() {
            0
        } else {
            self.data[0].len()
        }
    }

    /// Get element at (row, col).
    pub fn get(&self, row: usize, col: usize) -> f64 {
        self.data[row][col]
    }

    /// Set element at (row, col).
    pub fn set(&mut self, row: usize, col: usize, val: f64) {
        self.data[row][col] = val;
    }

    /// Exact matrix multiplication (deterministic, O(m·n·p)).
    pub fn exact_mul(&self, other: &Matrix) -> Matrix {
        assert_eq!(self.cols(), other.rows(), "Dimension mismatch for multiplication");
        let m = self.rows();
        let n = self.cols(); // also other.rows()
        let p = other.cols();
        let mut result = Matrix::zero(m, p);
        for i in 0..m {
            for k in 0..n {
                let a_ik = self.get(i, k);
                for j in 0..p {
                    let b_kj = other.get(k, j);
                    let cur = result.get(i, j);
                    result.set(i, j, cur + a_ik * b_kj);
                }
            }
        }
        result
    }
}