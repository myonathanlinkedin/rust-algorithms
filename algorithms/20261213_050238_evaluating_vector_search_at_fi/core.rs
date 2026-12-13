pub struct Vector {
    pub components: Vec<f32>,

}

impl Vector {
    /// Compute the squared Euclidean distance to another vector.
    /// Panics if dimensions differ.
    pub fn squared_distance(&self, other: &Vector) -> f32 {
        assert_eq!(
            self.components.len(),
            other.components.len(),
            "Dimension mismatch in distance computation"
        );
        self.components
            .iter()
            .zip(other.components.iter())
            .map(|(a, b)| {
                let diff = a - b;
                diff * diff
            })
            .sum()
    }
}
pub struct BruteForceIndex {
    pub vectors: Vec<Vector>,

}

impl BruteForceIndex {
    /// Construct a new index from a collection of vectors.
    pub fn new(vectors: Vec<Vector>) -> Self {
        Self { vectors }
    }

    /// Return the indices of the `k` nearest neighbours to `query`
    /// using squared Euclidean distance. If `k` exceeds the number of
    /// stored vectors, all indices are returned sorted by distance.
    pub fn query(&self, query: &Vector, k: usize) -> Vec<usize> {
        if self.vectors.is_empty() || k == 0 {
            return Vec::new();
        }

        // Compute distance for each stored vector.
        let mut distances: Vec<(f32, usize)> = self
            .vectors
            .iter()
            .enumerate()
            .map(|(idx, vec)| (vec.squared_distance(query), idx))
            .collect();

        // Sort by distance (ascending). `partial_cmp` is safe because
        // squared Euclidean distance never yields NaN.
        distances.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());

        // Determine the actual number of results to return.
        let limit = if k > distances.len() {
            distances.len()
        } else {
            k
        };

        distances.iter().take(limit).map(|&(_, idx)| idx).collect()
    }
}

/// Compute the average recall at `k` over a set of queries.
///
/// * `ground_truth` – a vector where each entry contains the exact
///   top‑`k` neighbour indices for a query.
/// * `retrieved` – a vector where each entry contains the indices
///   returned by an approximate method for the same query.
/// * `k` – the retrieval depth (must be > 0).
///
/// The function panics if the lengths of `ground_truth` and `retrieved`
/// differ, or if any inner vector is shorter than `k`.
pub fn recall_at_k(ground_truth: &Vec<Vec<usize>>, retrieved: &Vec<Vec<usize>>, k: usize) -> f32 {
    assert!(k > 0, "k must be positive for recall computation");
    assert_eq!(
        ground_truth.len(),
        retrieved.len(),
        "Ground truth and retrieved must have the same number of queries"
    );

    let mut total_recall = 0.0f32;
    let query_count = ground_truth.len() as f32;

    for (gt, ret) in ground_truth.iter().zip(retrieved.iter()) {
        assert!(
            gt.len() >= k,
            "Ground truth entry has fewer than k elements"
        );
        // Build a set of the retrieved indices for O(1) lookup.
        let ret_set: std::collections::HashSet<usize> = ret.iter().cloned().collect();
        let mut hit = 0usize;
        for &gt_idx in gt.iter().take(k) {
            if ret_set.contains(&gt_idx) {
                hit += 1;
            }
        }
        total_recall += (hit as f32) / (k as f32);
    }

    total_recall / query_count
}