mod core;
use core::Matrix;

fn main() {
    // Simple sanity check executed at runtime.
    let a = Matrix::from_vec(2, 3, vec![
        1.0, 2.0, 3.0,
        4.0, 5.0, 6.0,
    ]).unwrap();

    let b = Matrix::from_vec(3, 2, vec![
        7.0, 8.0,
        9.0, 10.0,
        11.0, 12.0,
    ]).unwrap();

    let expected = Matrix::from_vec(2, 2, vec![
        58.0, 64.0,
        139.0, 154.0,
    ]).unwrap();

    let naive = a.naive_mul(&b).unwrap();
    assert_eq!(naive, expected, "Naïve multiplication failed");

    let tiled = a.tiled_mul(&b, 2).unwrap();
    assert_eq!(tiled, expected, "Tiled multiplication failed");
}

// Unit tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_identity_multiplication() {
        // 3x3 identity matrix
        let id = Matrix::from_vec(3, 3, vec![
            1.0, 0.0, 0.0,
            0.0, 1.0, 0.0,
            0.0, 0.0, 1.0,
        ]).unwrap();

        // Random 3x3 matrix
        let m = Matrix::from_vec(3, 3, vec![
            2.5, -1.0, 4.0,
            0.0, 3.3, -2.2,
            7.1, 0.0, 1.0,
        ]).unwrap();

        let prod_naive = m.naive_mul(&id).unwrap();
        let prod_tiled = m.tiled_mul(&id, 2).unwrap();

        assert_eq!(prod_naive, m);
        assert_eq!(prod_tiled, m);
    }

    #[test]
    fn test_zero_sized_matrices() {
        let a = Matrix::new(0, 5);
        let b = Matrix::new(5, 0);
        // Multiplying zero‑row by zero‑col yields a 0x0 matrix
        let res = a.tiled_mul(&b, 1).unwrap();
        assert_eq!(res.rows(), 0);
        assert_eq!(res.cols(), 0);
    }

    #[test]
    fn test_mismatched_dimensions_error() {
        let a = Matrix::new(2, 3);
        let b = Matrix::new(4, 2);
        assert!(a.naive_mul(&b).is_err());
        assert!(a.tiled_mul(&b, 2).is_err());
    }

    #[test]
    fn test_tile_size_edge_cases() {
        // 4x4 matrices with tile size that does not divide dimensions evenly
        let a = Matrix::from_vec(4, 4, (0..16).map(|x| x as f64).collect()).unwrap();
        let b = Matrix::from_vec(4, 4, (0..16).rev().map(|x| x as f64).collect()).unwrap();

        let naive = a.naive_mul(&b).unwrap();
        let tiled = a.tiled_mul(&b, 3).unwrap(); // tile size 3 -> edge tiles of size 1
        assert_eq!(naive, tiled);
    }

    #[test]
    fn test_tile_size_zero_error() {
        let a = Matrix::new(2, 2);
        let b = Matrix::new(2, 2);
        assert!(a.tiled_mul(&b, 0).is_err());
    }
}