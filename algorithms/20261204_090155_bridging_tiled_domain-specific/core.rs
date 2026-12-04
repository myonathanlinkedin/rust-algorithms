use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct Matrix {
    pub rows: usize,
    pub cols: usize,
    pub data: Vec<f64>,

}

impl Matrix {
    /// Creates a new matrix filled with zeros.
    pub fn new(rows: usize, cols: usize) -> Self {
        let data = vec![0.0_f64; rows * cols];
        Matrix { rows, cols, data }
    }

    /// Constructs a matrix from a row‑major vector. Returns Err if length mismatches.
    pub fn from_vec(rows: usize, cols: usize, data: Vec<f64>) -> Result<Self, &'static str> {
        if data.len() != rows * cols {
            return Err("Data length does not match dimensions");
        }
        Ok(Matrix { rows, cols, data })
    }

    #[inline]
    pub fn rows(&self) -> usize {
        self.rows
    }

    #[inline]
    pub fn cols(&self) -> usize {
        self.cols
    }

    #[inline]
    fn index(&self, row: usize, col: usize) -> usize {
        row * self.cols + col
    }

    /// Retrieves the element at (row, col). Panics if out of bounds.
    pub fn get(&self, row: usize, col: usize) -> f64 {
        let idx = self.index(row, col);
        self.data[idx]
    }

    /// Sets the element at (row, col). Panics if out of bounds.
    pub fn set(&mut self, row: usize, col: usize, value: f64) {
        let idx = self.index(row, col);
        self.data[idx] = value;
    }

    /// Naïve O(n³) matrix multiplication.
    pub fn naive_mul(&self, other: &Matrix) -> Result<Matrix, &'static str> {
        if self.cols != other.rows {
            return Err("Incompatible dimensions for multiplication");
        }
        let mut result = Matrix::new(self.rows, other.cols);
        for i in 0..self.rows {
            for k in 0..self.cols {
                let a = self.get(i, k);
                for j in 0..other.cols {
                    let b = other.get(k, j);
                    let cur = result.get(i, j);
                    result.set(i, j, cur + a * b);
                }
            }
        }
        Ok(result)
    }

    /// Tiled matrix multiplication (a simple “nano‑kernel”).
    /// `tile` must be > 0. Handles edge tiles whose size is smaller than `tile`.
    pub fn tiled_mul(&self, other: &Matrix, tile: usize) -> Result<Matrix, &'static str> {
        if tile == 0 {
            return Err("Tile size must be greater than zero");
        }
        if self.cols != other.rows {
            return Err("Incompatible dimensions for multiplication");
        }
        let m = self.rows;
        let n = other.cols;
        let p = self.cols; // == other.rows
        let mut result = Matrix::new(m, n);

        // Iterate over tiles of the output matrix.
        for i0 in (0..m).step_by(tile) {
            for j0 in (0..n).step_by(tile) {
                // Compute one tile of C = A * B
                for k0 in (0..p).step_by(tile) {
                    // Determine actual tile extents (may be smaller at borders)
                    let i_max = usize::min(i0 + tile, m);
                    let j_max = usize::min(j0 + tile, n);
                    let k_max = usize::min(k0 + tile, p);
                    for i in i0..i_max {
                        for k in k0..k_max {
                            let a = self.get(i, k);
                            for j in j0..j_max {
                                let b = other.get(k, j);
                                let cur = result.get(i, j);
                                result.set(i, j, cur + a * b);
                            }
                        }
                    }
                }
            }
        }
        Ok(result)
    }
}

// Implement Display for pretty‑printing (useful in debugging)
impl fmt::Display for Matrix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for i in 0..self.rows {
            for j in 0..self.cols {
                write!(f, "{:8.3} ", self.get(i, j))?;
            }
            if i + 1 != self.rows {
                writeln!(f)?;
            }
        }
        Ok(())
    }
}