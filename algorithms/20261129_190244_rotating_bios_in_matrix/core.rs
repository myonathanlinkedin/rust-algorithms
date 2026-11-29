use std::fmt::Debug;

/// A generic square matrix stored in row‑major order.
///
/// The matrix owns its data and provides in‑place rotation operations.
/// All operations are verified to work only on square matrices; otherwise
/// an error is returned.
#[derive(Debug, Clone, PartialEq)]
pub struct Matrix<T>
where
    T: Clone + Debug,
{
    pub data: Vec<Vec<T>>,
}

impl<T> Matrix<T>
where
    T: Clone + Debug,
{
    /// Constructs a new `Matrix` from a two‑dimensional vector.
    ///
    /// Returns `Err` if the supplied rows do not all have the same length,
    /// i.e. the input is not a proper rectangular matrix.
    pub fn new(data: Vec<Vec<T>>) -> Result<Self, &'static str> {
        if data.is_empty() {
            return Ok(Matrix { data });
        }
        let row_len = data[0].len();
        if data.iter().any(|row| row.len() != row_len) {
            return Err("All rows must have the same length");
        }
        Ok(Matrix { data })
    }

    /// Returns the dimension `n` of the square matrix (`n x n`).
    ///
    /// If the matrix is not square, `None` is returned.
    pub fn dim(&self) -> Option<usize> {
        let rows = self.data.len();
        if rows == 0 {
            return Some(0);
        }
        if self.data.iter().all(|row| row.len() == rows) {
            Some(rows)
        } else {
            None
        }
    }

    /// Rotates the matrix 90 degrees clockwise **in‑place**.
    ///
    /// The algorithm works layer by layer, swapping four elements at a time.
    /// Time complexity: O(n²), Space complexity: O(1) additional.
    pub fn rotate_clockwise(&mut self) -> Result<(), &'static str> {
        let n = match self.dim() {
            Some(d) => d,
            None => return Err("Matrix must be square to rotate"),
        };
        // No work needed for empty or 1×1 matrices.
        if n <= 1 {
            return Ok(());
        }

        for layer in 0..n / 2 {
            let first = layer;
            let last = n - 1 - layer;
            for i in first..last {
                let offset = i - first;

                // Save top
                let top = self.data[first][i].clone();

                // left -> top
                self.data[first][i] = self.data[last - offset][first].clone();

                // bottom -> left
                self.data[last - offset][first] = self.data[last][last - offset].clone();

                // right -> bottom
                self.data[last][last - offset] = self.data[i][last].clone();

                // top (saved) -> right
                self.data[i][last] = top;
            }
        }
        Ok(())
    }

    /// Rotates the matrix 90 degrees counter‑clockwise **in‑place**.
    ///
    /// Implemented by performing three clockwise rotations, which is
    /// mathematically equivalent and keeps the code simple.
    pub fn rotate_counterclockwise(&mut self) -> Result<(), &'static str> {
        // Three clockwise rotations = one counter‑clockwise rotation.
        for _ in 0..3 {
            self.rotate_clockwise()?;
        }
        Ok(())
    }
}

// Stand‑alone helper functions that operate directly on `Vec<Vec<T>>`.
// These are useful when the caller does not wish to wrap the data in a `Matrix`.

/// Rotates a square matrix represented as `Vec<Vec<T>>` 90° clockwise.
///
/// Returns `Ok(())` on success or an error string if the matrix is not square.
pub fn rotate_clockwise<T>(matrix: &mut Vec<Vec<T>>) -> Result<(), &'static str>
where
    T: Clone + Debug,
{
    let n = matrix.len();
    if n == 0 {
        return Ok(());
    }
    if matrix.iter().any(|row| row.len() != n) {
        return Err("Matrix must be square to rotate");
    }

    for layer in 0..n / 2 {
        let first = layer;
        let last = n - 1 - layer;
        for i in first..last {
            let offset = i - first;

            let top = matrix[first][i].clone();

            matrix[first][i] = matrix[last - offset][first].clone();
            matrix[last - offset][first] = matrix[last][last - offset].clone();
            matrix[last][last - offset] = matrix[i][last].clone();
            matrix[i][last] = top;
        }
    }
    Ok(())
}

/// Rotates a square matrix represented as `Vec<Vec<T>>` 90° counter‑clockwise.
///
/// Returns `Ok(())` on success or an error string if the matrix is not square.
pub fn rotate_counterclockwise<T>(matrix: &mut Vec<Vec<T>>) -> Result<(), &'static str>
where
    T: Clone + Debug,
{
    // Three clockwise rotations achieve a single counter‑clockwise rotation.
    for _ in 0..3 {
        rotate_clockwise(matrix)?;
    }
    Ok(())
}