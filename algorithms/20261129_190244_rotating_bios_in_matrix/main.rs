mod core;
use core::{rotate_clockwise, rotate_counterclockwise, Matrix};

fn main() {
    // Simple sanity checks executed at runtime.
    // These are not exhaustive; the comprehensive test suite follows.
    let mut m = Matrix::new(vec![
        vec![1, 2, 3],
        vec![4, 5, 6],
        vec![7, 8, 9],
    ])
    .expect("valid matrix");
    m.rotate_clockwise().expect("rotation succeeds");
    assert_eq!(
        m,
        Matrix::new(vec![
            vec![7, 4, 1],
            vec![8, 5, 2],
            vec![9, 6, 3],
        ])
        .unwrap()
    );

    // Counter‑clockwise should bring it back to original.
    m.rotate_counterclockwise().expect("rotation succeeds");
    assert_eq!(
        m,
        Matrix::new(vec![
            vec![1, 2, 3],
            vec![4, 5, 6],
            vec![7, 8, 9],
        ])
        .unwrap()
    );
}

// ---------------------------------------------------------------------------
// Unit tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;
    use super::core::Matrix;

    #[test]
    fn test_empty_matrix() {
        let mut empty: Vec<Vec<i32>> = vec![];
        rotate_clockwise(&mut empty).unwrap();
        assert!(empty.is_empty());

        let mut m = Matrix::new(empty.clone()).unwrap();
        m.rotate_clockwise().unwrap();
        assert_eq!(m.data, empty);
    }

    #[test]
    fn test_one_by_one() {
        let mut m = vec![vec![42]];
        rotate_clockwise(&mut m).unwrap();
        assert_eq!(m, vec![vec![42]]);

        let mut mat = Matrix::new(m.clone()).unwrap();
        mat.rotate_counterclockwise().unwrap();
        assert_eq!(mat.data, m);
    }

    #[test]
    fn test_two_by_two() {
        let mut m = vec![
            vec![1, 2],
            vec![3, 4],
        ];
        rotate_clockwise(&mut m).unwrap();
        assert_eq!(m, vec![
            vec![3, 1],
            vec![4, 2],
        ]);

        rotate_counterclockwise(&mut m).unwrap();
        assert_eq!(m, vec![
            vec![1, 2],
            vec![3, 4],
        ]);
    }

    #[test]
    fn test_three_by_three() {
        let original = vec![
            vec![1, 2, 3],
            vec![4, 5, 6],
            vec![7, 8, 9],
        ];
        let mut m = original.clone();
        rotate_clockwise(&mut m).unwrap();
        assert_eq!(m, vec![
            vec![7, 4, 1],
            vec![8, 5, 2],
            vec![9, 6, 3],
        ]);

        rotate_counterclockwise(&mut m).unwrap();
        assert_eq!(m, original);
    }

    #[test]
    fn test_four_by_four() {
        let original = vec![
            vec![ 1,  2,  3,  4],
            vec![ 5,  6,  7,  8],
            vec![ 9, 10, 11, 12],
            vec![13, 14, 15, 16],
        ];
        let mut m = original.clone();
        rotate_clockwise(&mut m).unwrap();
        assert_eq!(m, vec![
            vec![13, 9, 5, 1],
            vec![14,10,6, 2],
            vec![15,11,7, 3],
            vec![16,12,8, 4],
        ]);

        rotate_counterclockwise(&mut m).unwrap();
        assert_eq!(m, original);
    }

    #[test]
    fn test_non_square_error() {
        let mut rect = vec![
            vec![1, 2, 3],
            vec![4, 5, 6],
        ];
        assert!(rotate_clockwise(&mut rect).is_err());

        let mat = Matrix::new(rect.clone()).unwrap();
        assert!(mat.rotate_clockwise().is_err());
    }

    #[test]
    fn test_matrix_struct_methods() {
        let mut mat = Matrix::new(vec![
            vec!['a', 'b'],
            vec!['c', 'd'],
        ])
        .unwrap();

        mat.rotate_clockwise().unwrap();
        assert_eq!(
            mat,
            Matrix::new(vec![
                vec!['c', 'a'],
                vec!['d', 'b'],
            ])
            .unwrap()
        );

        mat.rotate_counterclockwise().unwrap();
        assert_eq!(
            mat,
            Matrix::new(vec![
                vec!['a', 'b'],
                vec!['c', 'd'],
            ])
            .unwrap()
        );
    }

    #[test]
    fn test_large_matrix_performance() {
        // Build a 100×100 matrix with increasing numbers.
        let size = 100usize;
        let mut data = Vec::with_capacity(size);
        for i in 0..size {
            let mut row = Vec::with_capacity(size);
            for j in 0..size {
                row.push(i * size + j);
            }
            data.push(row);
        }

        // Rotate clockwise and then counter‑clockwise; the result must equal the original.
        let mut m = data.clone();
        rotate_clockwise(&mut m).unwrap();
        rotate_counterclockwise(&mut m).unwrap();
        assert_eq!(m, data);
    }
}