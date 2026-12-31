use std::fmt::Debug;

#[derive(Debug, Clone, PartialEq)]
pub struct Graph {
    pub adjacency: Vec<Vec<f64>>,

}

impl Graph {
    pub fn new(adjacency: Vec<Vec<f64>>) -> Self {
        let n = adjacency.len();
        for row in &adjacency {
            assert_eq!(row.len(), n, "Adjacency matrix must be square");
        }
        Self { adjacency }
    }

    pub fn degree_matrix(&self) -> Vec<Vec<f64>> {
        let n = self.adjacency.len();
        let mut d = vec![vec![0.0; n]; n];
        for i in 0..n {
            let sum: f64 = self.adjacency[i].iter().sum();
            d[i][i] = sum;
        }
        d
    }

    pub fn laplacian(&self) -> Vec<Vec<f64>> {
        let n = self.adjacency.len();
        let mut l = vec![vec![0.0; n]; n];
        for i in 0..n {
            for j in 0..n {
                if i == j {
                    l[i][j] = self.adjacency[i][j];
                } else {
                    l[i][j] = -self.adjacency[i][j];
                }
            }
        }
        l
    }

    pub fn apply_filter(&self, signal: &GraphSignal, alpha: &[f64]) -> GraphSignal {
        let n = self.adjacency.len();
        assert_eq!(signal.values.len(), n, "Signal length must match graph size");
        let mut result = vec![0.0; n];
        let mut current = signal.values.clone();
        for (k, &coeff) in alpha.iter().enumerate() {
            if coeff != 0.0 {
                for i in 0..n {
                    result[i] += coeff * current[i];
                }
            }
            if k < alpha.len() - 1 {
                current = Self::matrix_vector_mul(&self.adjacency, &current);
            }
        }
        GraphSignal { values: result }
    }

    fn matrix_vector_mul(matrix: &Vec<Vec<f64>>, vector: &Vec<f64>) -> Vec<f64> {
        let n = matrix.len();
        let mut res = vec![0.0; n];
        for i in 0..n {
            let mut sum = 0.0;
            for j in 0..n {
                sum += matrix[i][j] * vector[j];
            }
            res[i] = sum;
        }
        res
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct GraphSignal {
    pub values: Vec<f64>,

}

impl GraphSignal {
    pub fn new(values: Vec<f64>) -> Self {
        Self { values }
    }
}