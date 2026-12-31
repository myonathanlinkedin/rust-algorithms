mod core;

use core::{Graph, GraphSignal};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_degree_matrix() {
        let adj = vec![
            vec![0.0, 1.0, 0.0],
            vec![1.0, 0.0, 1.0],
            vec![0.0, 1.0, 0.0],
        ];
        let g = Graph::new(adj);
        let d = g.degree_matrix();
        let expected = vec![
            vec![1.0, 0.0, 0.0],
            vec![0.0, 2.0, 0.0],
            vec![0.0, 0.0, 1.0],
        ];
        assert_eq!(d, expected);
    }

    #[test]
    fn test_laplacian() {
        let adj = vec![
            vec![0.0, 1.0, 0.0],
            vec![1.0, 0.0, 1.0],
            vec![0.0, 1.0, 0.0],
        ];
        let g = Graph::new(adj);
        let l = g.laplacian();
        let expected = vec![
            vec![0.0, -1.0, 0.0],
            vec![-1.0, 0.0, -1.0],
            vec![0.0, -1.0, 0.0],
        ];
        assert_eq!(l, expected);
    }

    #[test]
    fn test_apply_filter_identity() {
        let adj = vec![
            vec![0.0, 1.0],
            vec![1.0, 0.0],
        ];
        let g = Graph::new(adj);
        let signal = GraphSignal::new(vec![1.0, 2.0]);
        let alpha = vec![1.0];
        let filtered = g.apply_filter(&signal, &alpha);
        assert_eq!(filtered, signal);
    }

    #[test]
    fn test_apply_filter_diffusion() {
        let adj = vec![
            vec![0.0, 1.0, 0.0],
            vec![1.0, 0.0, 1.0],
            vec![0.0, 1.0, 0.0],
        ];
        let g = Graph::new(adj);
        let signal = GraphSignal::new(vec![1.0, 0.0, 0.0]);
        let alpha = vec![0.5, 0.5];
        let filtered = g.apply_filter(&signal, &alpha);
        let expected = GraphSignal::new(vec![0.5, 0.5, 0.0]);
        assert_eq!(filtered, expected);
    }

    #[test]
    fn test_empty_graph() {
        let adj: Vec<Vec<f64>> = vec![];
        let g = Graph::new(adj);
        let signal = GraphSignal::new(vec![]);
        let alpha = vec![1.0];
        let filtered = g.apply_filter(&signal, &alpha);
        assert_eq!(filtered, signal);
    }
}

fn main() {
    println!("Graph signal processing module compiled successfully.");
}