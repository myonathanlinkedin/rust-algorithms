use std::f64;

#[derive(Debug, Clone, PartialEq)]
pub struct Cluster {
    /// Unique identifier of the cluster (original point index or generated merge id)
    pub id: usize,
    /// Number of original points contained in the cluster
    pub size: usize,
    /// Centroid of the cluster in Euclidean space
    pub centroid: Vec<f64>,

}

impl Cluster {
    /// Create a singleton cluster from a point.
    pub fn from_point(id: usize, point: Vec<f64>) -> Self {
        Self {
            id,
            size: 1,
            centroid: point,
        }
    }
}

/// Compute the Ward linkage distance (increase in SSE) between two clusters.
///
/// Δ = (|A| * |B|) / (|A| + |B|) * ||c_A - c_B||²
pub fn ward_distance(a: &Cluster, b: &Cluster) -> f64 {
    let size_a = a.size as f64;
    let size_b = b.size as f64;
    let mut sq_dist = 0.0;
    for (x, y) in a.centroid.iter().zip(b.centroid.iter()) {
        let diff = x - y;
        sq_dist += diff * diff;
    }
    (size_a * size_b) / (size_a + size_b) * sq_dist
}

/// Merge two clusters into a new one, computing the new centroid.
///
/// The new cluster receives `new_id` as its identifier.
pub fn merge_clusters(a: &Cluster, b: &Cluster, new_id: usize) -> Cluster {
    let total_size = a.size + b.size;
    let mut new_centroid = Vec::with_capacity(a.centroid.len());
    for (x, y) in a.centroid.iter().zip(b.centroid.iter()) {
        let weighted = (*x * a.size as f64 + *y * b.size as f64) / total_size as f64;
        new_centroid.push(weighted);
    }
    Cluster {
        id: new_id,
        size: total_size,
        centroid: new_centroid,
    }
}

/// Perform Ward's hierarchical agglomerative clustering.
///
/// Returns a vector of merges. Each entry is a tuple `(id_a, id_b, distance)`,
/// where `id_a` and `id_b` are the identifiers of the merged clusters and
/// `distance` is the Ward linkage value at which they were merged.
///
/// The function runs in O(n³) time, which is acceptable for modest test sizes.
pub fn ward_hac(points: Vec<Vec<f64>>) -> Vec<(usize, usize, f64)> {
    let n = points.len();
    if n <= 1 {
        return Vec::new();
    }

    // Initialise singleton clusters.
    let mut clusters: Vec<Cluster> = points
        .into_iter()
        .enumerate()
        .map(|(i, p)| Cluster::from_point(i, p))
        .collect();

    // Resulting merge list.
    let mut merges: Vec<(usize, usize, f64)> = Vec::with_capacity(n - 1);

    // Identifier for newly created clusters.
    let mut next_id = n;

    // Main loop: repeat until a single cluster remains.
    while clusters.len() > 1 {
        // Find the pair with minimal Ward distance.
        let mut best_i = 0usize;
        let mut best_j = 1usize;
        let mut best_dist = ward_distance(&clusters[0], &clusters[1]);

        for i in 0..clusters.len() {
            for j in (i + 1)..clusters.len() {
                let d = ward_distance(&clusters[i], &clusters[j]);
                if d < best_dist {
                    best_dist = d;
                    best_i = i;
                    best_j = j;
                }
            }
        }

        // Record the merge.
        let id_a = clusters[best_i].id;
        let id_b = clusters[best_j].id;
        merges.push((id_a, id_b, best_dist));

        // Create the new merged cluster.
        let new_cluster = {
            // Clone needed because we will remove elements later.
            let (a, b) = {
                let a_ref = &clusters[best_i];
                let b_ref = &clusters[best_j];
                (a_ref.clone(), b_ref.clone())
            };
            merge_clusters(&a, &b, next_id)
        };
        next_id += 1;

        // Remove the merged clusters from the vector.
        // Remove the larger index first to keep indices valid.
        if best_i > best_j {
            clusters.swap_remove(best_i);
            clusters.swap_remove(best_j);
        } else {
            clusters.swap_remove(best_j);
            clusters.swap_remove(best_i);
        }

        // Insert the new cluster.
        clusters.push(new_cluster);
    }

    merges
}