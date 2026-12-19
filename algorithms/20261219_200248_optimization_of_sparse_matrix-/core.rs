use std::sync::Arc;
use std::thread;

/// Compressed Sparse Row (CSR) representation of a sparse matrix.
#[derive(Debug, Clone, PartialEq)]
pub struct SparseMatrixCSR {
    /// Non-zero values.
    pub values: Vec<f64>,
    /// Column indices corresponding to each value.
    pub col_indices: Vec<usize>,
    /// Row pointer: row_ptr[i] is the index in `values` where row i starts.
    pub row_ptr: Vec<usize>,
    /// Number of rows.
    pub n_rows: usize,
    /// Number of columns.
    pub n_cols: usize,

}

impl SparseMatrixCSR {
    /// Create a new CSR matrix.
    pub fn new(
        values: Vec<f64>,
        col_indices: Vec<usize>,
        row_ptr: Vec<usize>,
        n_rows: usize,
        n_cols: usize,
    ) -> Self {
        assert_eq!(row_ptr.len(), n_rows + 1);
        assert_eq!(values.len(), col_indices.len());
        Self {
            values,
            col_indices,
            row_ptr,
            n_rows,
            n_cols,
        }
    }

    /// Sequential sparse matrix-vector multiplication.
    pub fn mul_vec_seq(&self, x: &[f64]) -> Vec<f64> {
        assert_eq!(x.len(), self.n_cols, "Vector length must match matrix columns");
        let mut result = vec![0.0; self.n_rows];
        for row in 0..self.n_rows {
            let start = self.row_ptr[row];
            let end = self.row_ptr[row + 1];
            let mut sum = 0.0;
            for idx in start..end {
                sum += self.values[idx] * x[self.col_indices[idx]];
            }
            result[row] = sum;
        }
        result
    }

    /// Parallel sparse matrix-vector multiplication using std::thread.
    pub fn mul_vec_parallel(&self, x: &[f64]) -> Vec<f64> {
        assert_eq!(x.len(), self.n_cols, "Vector length must match matrix columns");
        let num_threads = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1);
        let num_threads = std::cmp::min(num_threads, self.n_rows);
        let rows_per_thread = (self.n_rows + num_threads - 1) / num_threads;

        let matrix_arc = Arc::new(self.clone());
        let x_arc = Arc::new(x.to_vec());

        let mut handles = Vec::with_capacity(num_threads);
        for i in 0..num_threads {
            let start = i * rows_per_thread;
            let end = std::cmp::min(start + rows_per_thread, self.n_rows);
            if start >= end {
                break;
            }
            let matrix_clone = Arc::clone(&matrix_arc);
            let x_clone = Arc::clone(&x_arc);
            let handle = thread::spawn(move || {
                let mut local = vec![0.0; end - start];
                for row in start..end {
                    let row_start = matrix_clone.row_ptr[row];
                    let row_end = matrix_clone.row_ptr[row + 1];
                    let mut sum = 0.0;
                    for idx in row_start..row_end {
                        sum += matrix_clone.values[idx] * x_clone[matrix_clone.col_indices[idx]];
                    }
                    local[row - start] = sum;
                }
                (start, local)
            });
            handles.push(handle);
        }

        let mut result = vec![0.0; self.n_rows];
        for handle in handles {
            let (start, local) = handle.join().expect("Thread panicked");
            result[start..start + local.len()].copy_from_slice(&local);
        }
        result
    }
}