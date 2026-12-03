use crate::types::Matrix;

pub struct Lcg {
    pub state: u64,

}

impl Lcg {
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1);
        self.state
    }

    pub fn next_usize(&mut self, bound: usize) -> usize {
        (self.next_u64() % bound as u64) as usize
    }
}

pub fn approximate_matrix_multiply(a: &Matrix, b: &Matrix, sample_size: usize, seed: u64) -> Matrix {
    assert_eq!(a.cols, b.rows);
    assert!(sample_size > 0);
    let k = a.cols;
    let mut sum = Matrix::zero(a.rows, b.cols);
    let mut rng = Lcg::new(seed);
    for _ in 0..sample_size {
        let idx = rng.next_usize(k);
        let col = a.column(idx);
        let row = b.row(idx);
        let outer = Matrix::outer_product(&col, &row);
        sum = sum.add(&outer);
    }
    let factor = k as f64 / sample_size as f64;
    sum.scale(factor)
}