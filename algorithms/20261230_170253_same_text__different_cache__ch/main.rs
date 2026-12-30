mod core;
use core::{CacheDiff, KVCache};

fn main() {
    // Simple runtime sanity check.
    let mut cache_a = KVCache::new(3);
    let mut cache_b = KVCache::new(3);

    cache_a.insert(0, vec![0.1, 0.2, 0.3]);
    cache_a.insert(2, vec![1.0, 2.0, 3.0]);

    cache_b.insert(0, vec![0.1, 0.2, 0.30001]); // within epsilon
    cache_b.insert(1, vec![5.0, 5.0, 5.0]);      // only in B
    cache_b.insert(2, vec![1.0, 2.1, 3.0]);     // differs beyond epsilon

    let diff = cache_a.compare(&cache_b, 0.0001);
    assert_eq!(
        diff,
        CacheDiff {
            same: 1,
            diff: 1,
            missing_in_self: 1,
            missing_in_other: 0
        }
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_caches_compare() {
        let c1 = KVCache::new(0);
        let c2 = KVCache::new(0);
        let diff = c1.compare(&c2, 0.001);
        assert_eq!(
            diff,
            CacheDiff {
                same: 0,
                diff: 0,
                missing_in_self: 0,
                missing_in_other: 0
            }
        );
    }

    #[test]
    fn identical_caches() {
        let mut c1 = KVCache::new(2);
        let mut c2 = KVCache::new(2);
        c1.insert(0, vec![1.0, 2.0]);
        c1.insert(1, vec![3.0, 4.0]);
        c2.insert(0, vec![1.0, 2.0]);
        c2.insert(1, vec![3.0, 4.0]);

        let diff = c1.compare(&c2, 1e-6);
        assert_eq!(
            diff,
            CacheDiff {
                same: 2,
                diff: 0,
                missing_in_self: 0,
                missing_in_other: 0
            }
        );
    }

    #[test]
    fn differing_values() {
        let mut c1 = KVCache::new(1);
        let mut c2 = KVCache::new(1);
        c1.insert(0, vec![0.0, 0.0]);
        c2.insert(0, vec![0.0, 0.1]); // difference > epsilon

        let diff = c1.compare(&c2, 0.05);
        assert_eq!(
            diff,
            CacheDiff {
                same: 0,
                diff: 1,
                missing_in_self: 0,
                missing_in_other: 0
            }
        );
    }

    #[test]
    fn missing_entries() {
        let mut c1 = KVCache::new(3);
        let mut c2 = KVCache::new(3);
        c1.insert(0, vec![1.0]);
        // c1 missing token 1 and 2
        c2.insert(1, vec![2.0]);
        c2.insert(2, vec![3.0]);

        let diff = c1.compare(&c2, 0.001);
        assert_eq!(
            diff,
            CacheDiff {
                same: 0,
                diff: 0,
                missing_in_self: 2, // tokens 1,2 present only in B
                missing_in_other: 1 // token 0 present only in A
            }
        );
    }

    #[test]
    fn growth_behavior() {
        let mut cache = KVCache::new(1);
        // Insert at an index beyond current capacity; should auto‑grow.
        cache.insert(5, vec![9.9]);
        assert_eq!(cache.get(5), Some(&vec![9.9]));
        assert_eq!(cache.entries.len(), 6);
    }
}