mod types;
mod engine;

use types::types::Matrix;
use engine::engine::transpose;

fn main() {
    // Empty matrix
    let empty: Matrix<i32> = Matrix::new(0, 0, 0);
    let transposed_empty = transpose(&empty);
    assert_eq!(transposed_empty.rows, 0);
    assert_eq!(transposed_empty.cols, 0);
    assert_eq!(transposed_empty.data, Vec::<i32>::new());

    // 1xN matrix
    let row_vec = vec![vec![1, 2, 3, 4, 5]];
    let m1 = Matrix::from_vec(row_vec.clone());
    let t1 = transpose(&m1);
    let expected1 = Matrix::from_vec(vec![
        vec![1],
        vec![2],
        vec![3],
        vec![4],
        vec![5],
    ]);
    assert_eq!(t1, expected1);

    // Nx1 matrix
    let col_vec = vec![
        vec![10],
        vec![20],
        vec![30],
    ];
    let m2 = Matrix::from_vec(col_vec.clone());
    let t2 = transpose(&m2);
    let expected2 = Matrix::from_vec(vec![vec![10, 20, 30]]);
    assert_eq!(t2, expected2);

    // Square matrix 4x4
    let square = Matrix::from_vec(vec![
        vec![1, 2, 3, 4],
        vec![5, 6, 7, 8],
        vec![9, 10, 11, 12],
        vec![13, 14, 15, 16],
    ]);
    let t_square = transpose(&square);
    let expected_square = Matrix::from_vec(vec![
        vec![1, 5, 9, 13],
        vec![2, 6, 10, 14],
        vec![3, 7, 11, 15],
        vec![4, 8, 12, 16],
    ]);
    assert_eq!(t_square, expected_square);

    // Rectangular matrix 3x5
    let rect = Matrix::from_vec(vec![
        vec![1, 2, 3, 4, 5],
        vec![6, 7, 8, 9, 10],
        vec![11, 12, 13, 14, 15],
    ]);
    let t_rect = transpose(&rect);
    let expected_rect = Matrix::from_vec(vec![
        vec![1, 6, 11],
        vec![2, 7, 12],
        vec![3, 8, 13],
        vec![4, 9, 14],
        vec![5, 10, 15],
    ]);
    assert_eq!(t_rect, expected_rect);

    // Larger matrix to exercise recursion (e.g., 64x64)
    let size = 64usize;
    let mut data = Vec::with_capacity(size);
    for i in 0..size {
        let mut row = Vec::with_capacity(size);
        for j in 0..size {
            row.push((i * size + j) as u32);
        }
        data.push(row);
    }
    let large = Matrix::from_vec(data.clone());
    let t_large = transpose(&large);
    // Verify a few random positions
    assert_eq!(*t_large.get(0, 0), 0);
    assert_eq!(*t_large.get(10, 20), (20 * size + 10) as u32);
    assert_eq!(*t_large.get(63, 63), (63 * size + 63) as u32);

    // Demonstration output (optional, not required for verification)
    // println!("All tests passed.");
}