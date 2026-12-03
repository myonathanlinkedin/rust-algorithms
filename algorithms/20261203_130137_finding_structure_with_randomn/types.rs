#[derive(Debug, Clone, PartialEq)]
pub struct Matrix {
    pub rows: usize,
    pub cols: usize,
    pub data: Vec<Vec<f64>>,

}

impl Matrix {
    pub fn new(rows: usize, cols: usize, data: Vec<Vec<f64>>) -> Self {
        assert_eq!(data.len(), rows);
        for row in &data {
            assert_eq!(row.len(), cols);
        }
        Self { rows, cols, data }
    }

    pub fn zero(rows: usize, cols: usize) -> Self {
        Self {
            rows,
            cols,
            data: vec![vec![0.0; cols]; rows],
        }
    }

    pub fn add(&self, other: &Matrix) -> Matrix {
        assert_eq!(self.rows, other.rows);
        assert_eq!(self.cols, other.cols);
        let mut result = Self::zero(self.rows, self.cols);
        for i in 0..self.rows {
            for j in 0..self.cols {
                result.data[i][j] = self.data[i][j] + other.data[i][j];
            }
        }
        result
    }

    pub fn mul(&self, other: &Matrix) -> Matrix {
        assert_eq!(self.cols, other.rows);
        let mut result = Self::zero(self.rows, other.cols);
        for i in 0..self.rows {
            for k in 0..self.cols {
                let a = self.data[i][k];
                for j in 0..other.cols {
                    result.data[i][j] += a * other.data[k][j];
                }
            }
        }
        result
    }

    pub fn outer_product(col: &[f64], row: &[f64]) -> Matrix {
        let m = col.len();
        let n = row.len();
        let mut data = vec![vec![0.0; n]; m];
        for i in 0..m {
            for j in 0..n {
                data[i][j] = col[i] * row[j];
            }
        }
        Matrix { rows: m, cols: n, data }
    }

    pub fn scale(&self, factor: f64) -> Matrix {
        let mut result = Self::zero(self.rows, self.cols);
        for i in 0..self.rows {
            for j in 0..self.cols {
                result.data[i][j] = self.data[i][j] * factor;
            }
        }
        result
    }

    pub fn column(&self, idx: usize) -> Vec<f64> {
        assert!(idx < self.cols);
        let mut col = Vec::with_capacity(self.rows);
        for i in 0..self.rows {
            col.push(self.data[i][idx]);
        }
        col
    }

    pub fn row(&self, idx: usize) -> Vec<f64> {
        assert!(idx < self.rows);
        self.data[idx].clone()
    }
}