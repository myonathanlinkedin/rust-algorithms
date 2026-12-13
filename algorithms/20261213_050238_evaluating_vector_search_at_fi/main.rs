mod core;

use core::{Vector, BruteForceIndex, recall_at_k};

fn main() {
    // Simple demonstration with a tiny dataset.
    let db = vec![
        Vector { components: vec![0.0, 0.0] },
        Vector { components: vec![1.0, 1.0] },
        Vector { components: vec![2.0, 2.0] },
    ];
    let index = BruteForceIndex::new(db);
    let query = Vector { components: vec![1.1, 1.1] };
    let top = index.query(&query, 2);
    assert_eq!(top, vec![1, 2]); // nearest indices
    println!("Demo passed – top‑2 indices: {:?}", top);
}

#[cfg(test)]
mod tests {
    use super::*;
    // --------------------------------------------------------------------
    // Simple deterministic linear congruential generator (LCG) for reproducible tests.
    // --------------------------------------------------------------------
    struct Lcg {
        state: u64,
    }

    impl Lcg {
        fn new(seed: u64) -> Self {
            Self { state: seed }
        }

        fn next_f32(&mut self) -> f32 {
            // Parameters from Numerical Recipes.
            self.state = self
                .state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1);
            // Take the high 32 bits and map to [0,1).
            ((self.state >> 32) as u32) as f32 / (u32::MAX as f32 + 1.0)
        }
    }

    fn generate_random_vectors(num: usize, dim: usize, seed: u64) -> Vec<Vector> {
        let mut rng = Lcg::new(seed);
        let mut out = Vec::with_capacity(num);
        for _ in 0..num {
            let mut comps = Vec::with_capacity(dim);
            for _ in 0..dim {
                comps.push(rng.next_f32());
            }
            out.push(Vector { components: comps });
        }
        out
    }

    #[test]
    fn test_brute_force_top_k() {
        let db = vec![
            Vector { components: vec![0.0, 0.0] },
            Vector { components: vec![1.0, 0.0] },
            Vector { components: vec![0.0, 1.0] },
            Vector { components: vec![1.0, 1.0] },
        ];
        let index = BruteForceIndex::new(db);
        let query = Vector { components: vec![0.9, 0.1] };
        let top = index.query(&query, 2);
        // Expected: index 1 (distance 0.141) is closest.
        // Second closest is either index 0 or 3 (both ≈0.905).
        assert_eq!(top[0], 1);
        assert!(top[1] == 0 || top[1] == 3);
    }

    #[test]
    fn test_recall_perfect() {
        let db = generate_random_vectors(100, 8, 42);
        let index = BruteForceIndex::new(db.clone());
        let queries = generate_random_vectors(10, 8, 99);
        let k = 5;
        let ground: Vec<Vec<usize>> = queries.iter().map(|q| index.query(q, k)).collect();
        // Perfect retrieval: retrieved equals ground truth.
        let retrieved = ground.clone();
        let rec = recall_at_k(&ground, &retrieved, k);
        assert!((rec - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_recall_partial() {
        let db = generate_random_vectors(20, 4, 7);
        let index = BruteForceIndex::new(db.clone());
        let queries = generate_random_vectors(3, 4, 13);
        let k = 3;
        let ground: Vec<Vec<usize>> = queries.iter().map(|q| index.query(q, k)).collect();

        // Build a retrieved set that misses the first ground‑truth neighbour for each query.
        let mut retrieved = Vec::new();
        for gt in &ground {
            let mut r = gt.clone();
            // Replace the first element with a different index (wrap around).
            let bad = (gt[0] + 1) % db.len();
            r[0] = bad;
            retrieved.push(r);
        }

        let rec = recall_at_k(&ground, &retrieved, k);
        // Each query missed exactly 1 out of 3 neighbours → recall = 2/3.
        assert!((rec - (2.0 / 3.0)).abs() < 1e-6);
    }

    #[test]
    fn test_edge_cases() {
        // Empty database.
        let empty_db: Vec<Vector> = Vec::new();
        let index = BruteForceIndex::new(empty_db);
        let query = Vector { components: vec![0.0] };
        let top = index.query(&query, 5);
        assert!(top.is_empty());

        // k larger than database size.
        let db = vec![
            Vector { components: vec![0.0] },
            Vector { components: vec![1.0] },
        ];
        let index = BruteForceIndex::new(db);
        let top = index.query(&query, 10);
        assert_eq!(top, vec![0, 1]);
    }
}