mod core;
use core::{ward_hac, Cluster};

fn approx_eq(a: f64, b: f64, eps: f64) -> bool {
    (a - b).abs() < eps
}

fn main() {
    // Simple sanity check using a tiny dataset.
    let points = vec![
        vec![0.0, 0.0],
        vec![1.0, 0.0],
        vec![0.0, 10.0],
        vec![1.0, 10.0],
    ];
    let merges = ward_hac(points);
    // For 4 points we expect 3 merges.
    assert_eq!(merges.len(), 3);

    // First two merges should have distance 0.5 (pairs (0,1) and (2,3) in any order).
    let first_dist = merges[0].2;
    let second_dist = merges[1].2;
    assert!(approx_eq(first_dist, 0.5, 1e-9));
    assert!(approx_eq(second_dist, 0.5, 1e-9));

    // The final merge should have distance 100.0.
    let third_dist = merges[2].2;
    assert!(approx_eq(third_dist, 100.0, 1e-9));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_ward_basic() {
        // Four points forming two tight clusters.
        let points = vec![
            vec![0.0, 0.0],
            vec![1.0, 0.0],
            vec![0.0, 10.0],
            vec![1.0, 10.0],
        ];
        let merges = ward_hac(points);
        assert_eq!(merges.len(), 3);

        // Verify distances.
        let d0 = merges[0].2;
        let d1 = merges[1].2;
        let d2 = merges[2].2;

        // Two smallest distances should be equal (0.5) regardless of order.
        let eps = 1e-9;
        assert!(approx_eq(d0, 0.5, eps) || approx_eq(d1, 0.5, eps));
        assert!(approx_eq(d0, 0.5, eps) && approx_eq(d1, 0.5, eps));

        // Largest distance should be 100.
        assert!(approx_eq(d2, 100.0, eps));
    }

    #[test]
    fn test_single_point() {
        let points = vec![vec![3.14, 2.71]];
        let merges = ward_hac(points);
        assert!(merges.is_empty());
    }

    #[test]
    fn test_two_points() {
        let points = vec![vec![0.0, 0.0], vec![3.0, 4.0]];
        let merges = ward_hac(points);
        assert_eq!(merges.len(), 1);
        // Distance between points is 5, Δ = (1*1)/(2)*25 = 12.5
        assert!(approx_eq(merges[0].2, 12.5, 1e-9));
    }

    #[test]
    fn test_three_points_line() {
        // Points on a line: 0, 2, 5
        let points = vec![vec![0.0], vec![2.0], vec![5.0]];
        let merges = ward_hac(points);
        assert_eq!(merges.len(), 2);
        // First merge should be (0,1): Δ = (1*1)/2 * 4 = 2
        assert!(approx_eq(merges[0].2, 2.0, 1e-9));
        // After merging (0,1) size=2 centroid=1, distance to point 5: Δ = (2*1)/3 * 16 = 10.666...
        assert!(approx_eq(merges[1].2, 10.666666666666666, 1e-9));
    }
}