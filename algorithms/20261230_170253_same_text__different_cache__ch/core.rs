pub struct KVCache {
    // Each index corresponds to a token ID.
    // None indicates the token is not cached.
    pub entries: Vec<Option<Vec<f32>>>,

}

#[derive(Debug, Clone, PartialEq)]
pub struct CacheDiff {
    /// Number of token IDs present in both caches with values approximately equal.
    pub same: usize,
    /// Number of token IDs present in both caches but with differing values.
    pub diff: usize,
    /// Token IDs present only in the other cache.
    pub missing_in_self: usize,
    /// Token IDs present only in self cache.
    pub missing_in_other: usize,

}

impl KVCache {
    /// Creates a new cache capable of holding `size` distinct token IDs.
    /// All entries start as `None`.
    pub fn new(size: usize) -> Self {
        KVCache {
            entries: vec![None; size],
        }
    }

    /// Inserts a value for a given `token_id`.
    /// If `token_id` exceeds current capacity, the internal vector is grown.
    pub fn insert(&mut self, token_id: usize, value: Vec<f32>) {
        if token_id >= self.entries.len() {
            self.entries.resize(token_id + 1, None);
        }
        self.entries[token_id] = Some(value);
    }

    /// Retrieves a reference to the cached value for `token_id`, if any.
    pub fn get(&self, token_id: usize) -> Option<&Vec<f32>> {
        self.entries.get(token_id).and_then(|opt| opt.as_ref())
    }

    /// Compares `self` with `other` using an absolute tolerance `epsilon`.
    /// Returns a `CacheDiff` describing the relationship.
    pub fn compare(&self, other: &Self, epsilon: f32) -> CacheDiff {
        let max_len = usize::max(self.entries.len(), other.entries.len());
        let mut same = 0usize;
        let mut diff = 0usize;
        let mut missing_in_self = 0usize;
        let mut missing_in_other = 0usize;

        for idx in 0..max_len {
            let a = self.entries.get(idx).and_then(|opt| opt.as_ref());
            let b = other.entries.get(idx).and_then(|opt| opt.as_ref());

            match (a, b) {
                (Some(v_a), Some(v_b)) => {
                    if approx_eq(v_a, v_b, epsilon) {
                        same += 1;
                    } else {
                        diff += 1;
                    }
                }
                (None, Some(_)) => missing_in_self += 1,
                (Some(_), None) => missing_in_other += 1,
                (None, None) => {} // both missing – ignore
            }
        }

        CacheDiff {
            same,
            diff,
            missing_in_self,
            missing_in_other,
        }
    }
}

/// Returns true if two slices of `f32` are element‑wise within `epsilon`.
pub fn approx_eq(a: &[f32], b: &[f32], epsilon: f32) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter()
        .zip(b.iter())
        .all(|(x, y)| (x - y).abs() <= epsilon)
}