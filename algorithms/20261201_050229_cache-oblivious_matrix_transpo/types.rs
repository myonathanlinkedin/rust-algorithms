pub mod types {
    #[derive(Debug, Clone, PartialEq)]
    pub struct Matrix<T> {
        pub rows: usize,
        pub cols: usize,
        pub data: Vec<T>,

    }

    impl<T: Clone> Matrix<T> {
        /// Creates a new matrix filled with `value`.
        pub fn new(rows: usize, cols: usize, value: T) -> Self {
            let size = rows.checked_mul(cols).expect("Matrix size overflow");
            Matrix {
                rows,
                cols,
                data: vec![value; size],
            }
        }

        /// Constructs a matrix from a vector of rows.
        /// Panics if rows have inconsistent length.
        pub fn from_vec(rows: Vec<Vec<T>>) -> Self {
            let rows_len = rows.len();
            let cols_len = if rows_len == 0 { 0 } else { rows[0].len() };
            for r in &rows {
                assert_eq!(r.len(), cols_len, "All rows must have the same length");
            }
            let mut data = Vec::with_capacity(rows_len * cols_len);
            for r in rows {
                data.extend_from_slice(&r);
            }
            Matrix {
                rows: rows_len,
                cols: cols_len,
                data,
            }
        }

        /// Returns the element at (row, col).
        pub fn get(&self, row: usize, col: usize) -> &T {
            let idx = row
                .checked_mul(self.cols)
                .and_then(|v| v.checked_add(col))
                .expect("Index overflow");
            &self.data[idx]
        }

        /// Returns a mutable reference to the element at (row, col).
        pub fn get_mut(&mut self, row: usize, col: usize) -> &mut T {
            let idx = row
                .checked_mul(self.cols)
                .and_then(|v| v.checked_add(col))
                .expect("Index overflow");
            &mut self.data[idx]
        }

        /// Converts the matrix back to a Vec<Vec<T>> representation.
        pub fn to_vec(&self) -> Vec<Vec<T>> {
            let mut rows = Vec::with_capacity(self.rows);
            for r in 0..self.rows {
                let start = r * self.cols;
                let end = start + self.cols;
                rows.push(self.data[start..end].to_vec());
            }
            rows
        }
    }
}