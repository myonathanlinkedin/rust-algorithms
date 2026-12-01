pub mod engine {
    use crate::types::types::Matrix;

    const THRESHOLD: usize = 64; // base case size (rows * cols)

    /// Public API: cache‑oblivious transpose.
    pub fn transpose<T: Clone>(src: &Matrix<T>) -> Matrix<T> {
        let mut dst = Matrix::new(src.cols, src.rows, src.data[0].clone());
        // If source is empty, just return empty destination.
        if src.rows == 0 || src.cols == 0 {
            return dst;
        }
        transpose_recursive(
            src,
            0,
            0,
            src.rows,
            src.cols,
            &mut dst,
            0,
            0,
        );
        dst
    }

    fn transpose_recursive<T: Clone>(
        src: &Matrix<T>,
        src_row: usize,
        src_col: usize,
        rows: usize,
        cols: usize,
        dst: &mut Matrix<T>,
        dst_row: usize,
        dst_col: usize,
    ) {
        // Base case: small enough to copy directly.
        if rows * cols <= THRESHOLD {
            for i in 0..rows {
                for j in 0..cols {
                    let val = src.get(src_row + i, src_col + j).clone();
                    *dst.get_mut(dst_row + j, dst_col + i) = val;
                }
            }
            return;
        }

        // Recursive case: split the larger dimension.
        if rows >= cols {
            // Split rows.
            let rows_half = rows / 2;
            let rows_top = rows_half;
            let rows_bottom = rows - rows_half;

            // Top half
            transpose_recursive(
                src,
                src_row,
                src_col,
                rows_top,
                cols,
                dst,
                dst_row,
                dst_col,
            );
            // Bottom half
            transpose_recursive(
                src,
                src_row + rows_top,
                src_col,
                rows_bottom,
                cols,
                dst,
                dst_row,
                dst_col + rows_top,
            );
        } else {
            // Split columns.
            let cols_half = cols / 2;
            let cols_left = cols_half;
            let cols_right = cols - cols_half;

            // Left half
            transpose_recursive(
                src,
                src_row,
                src_col,
                rows,
                cols_left,
                dst,
                dst_row,
                dst_col,
            );
            // Right half
            transpose_recursive(
                src,
                src_row,
                src_col + cols_left,
                rows,
                cols_right,
                dst,
                dst_row + cols_left,
                dst_col,
            );
        }
    }
}