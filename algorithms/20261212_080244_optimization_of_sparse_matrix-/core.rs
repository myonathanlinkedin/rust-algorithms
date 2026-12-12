use std::sync::Arc;
use std::thread;
use std::cmp::min;

#[derive(Debug, Clone, PartialEq)]
pub struct CsrMatrix {
    pub rows: usize,
    pub cols: usize,
    pub values: Vec<f64>,
    pub col_indices: Vec<usize>,
    pub row_ptr: Vec<usize>,

}

impl CsrMatrix {
    pub fn new(rows: usize, cols: usize, values: Vec<f64>, col_indices: Vec<usize>, row_ptr: Vec<usize>) -> Self {
        assert_eq!(row_ptr.len(), rows + 1);
        assert_eq!(values.len(), col_indices.len());
        assert_eq!(row_ptr[rows], values.len());
        CsrMatrix { rows, cols, values, col_indices, row_ptr }
    }

    pub fn from_triplets(triplets: &[(usize, usize, f64)], rows: usize, cols: usize) -> Self {
        let mut row_vals: Vec<Vec<(usize, f64)>> = vec![Vec::new(); rows];
        for &(r, c, v) in triplets {
            assert!(r < rows && c < cols);
            row_vals[r].push((c, v));
        }
        let mut values = Vec::new();
        let mut col_indices = Vec::new();
        let mut row_ptr = Vec::with_capacity(rows + 1);
        row_ptr.push(0);
        for r in 0..rows {
            for &(c, v) in &row_vals[r] {
                values.push(v);
                col_indices.push(c);
            }
            row_ptr.push(values.len());
        }
        CsrMatrix { rows, cols, values, col_indices, row_ptr }
    }

    pub fn spmv(&self, x: &[f64]) -> Vec<f64> {
        assert_eq!(x.len(), self.cols);
        if self.rows == 0 {
            return Vec::new();
        }
        let n_threads = thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1);
        let chunk_size = (self.rows + n_threads - 1) / n_threads;
        let matrix = Arc::new(self.clone());
        let x = Arc::new(x.to_vec());
        let mut handles = Vec::with_capacity(n_threads);
        for i in 0..n_threads {
            let start = i * chunk_size;
            let end = min(start + chunk_size, self.rows);
            if start >= end {
                continue;
            }
            let matrix = Arc::clone(&matrix);
            let x = Arc::clone(&x);
            let handle = thread::spawn(move || {
                let mut local = vec![0.0; end - start];
                for row in start..end {
                    let row_start = matrix.row_ptr[row];
                    let row_end = matrix.row_ptr[row + 1];
                    let mut sum = 0.0;
                    for idx in row_start..row_end {
                        sum += matrix.values[idx] * x[matrix.col_indices[idx]];
                    }
                    local[row - start] = sum;
                }
                local
            });
            handles.push(handle);
        }
        let mut result = vec![0.0; self.rows];
        for (i, handle) in handles.into_iter().enumerate() {
            let local = handle.join().expect("thread panicked");
            let start = i * chunk_size;
            let end = min(start + chunk_size, self.rows);
            result[start..end].copy_from_slice(&local);
        }
        result
    }
}