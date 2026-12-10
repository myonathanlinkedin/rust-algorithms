mod core;
use core::core::{LSMTree};

fn main() {
    // Simple sanity checks executed at runtime.
    // These are also covered by the unit test suite below.
    let mut tree = LSMTree::new(3, 100, 4); // level targets: 100, 400, 1600

    // Level 0: add 60 (fits), then 50 (exceeds target, should be trimmed to 40)
    let sz1 = tree.add_sstable(0, 60);
    assert_eq!(sz1, 60);
    let sz2 = tree.add_sstable(0, 50);
    assert_eq!(sz2, 40); // only 40 space left in level 0

    // Level 1: add a table larger than remaining space (should be trimmed)
    let sz3 = tree.add_sstable(1, 500);
    assert_eq!(sz3, 400); // target for level 1 is 400

    // Verify totals
    assert_eq!(tree.total_size(), 60 + 40 + 400);
    assert_eq!(tree.sstable_count(0), 2);
    assert_eq!(tree.sstable_count(1), 1);
    assert_eq!(tree.sstable_count(2), 0);
}

// Unit tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_level_creation() {
        let level = core::core::Level::new(2, 50, 3);
        assert_eq!(level.index, 2);
        assert_eq!(level.target_total, 50 * 3usize.pow(2));
        assert_eq!(level.current_total(), 0);
    }

    #[test]
    fn test_adjusted_size() {
        let mut level = core::core::Level::new(0, 100, 2);
        // No tables yet, full room.
        assert_eq!(level.adjusted_size(80), 80);
        // Fill partially.
        level.add_sstable(30);
        assert_eq!(level.current_total(), 30);
        // Desired exceeds remaining (70 left, ask for 80)
        assert_eq!(level.adjusted_size(80), 70);
        // Fill completely.
        level.add_sstable(70);
        assert_eq!(level.current_total(), 100);
        // No room left.
        assert_eq!(level.adjusted_size(10), 0);
    }

    #[test]
    fn test_lsm_tree_basic() {
        let mut tree = LSMTree::new(2, 200, 5); // targets: 200, 1000
        // Add to level 0 within limit.
        let a = tree.add_sstable(0, 150);
        assert_eq!(a, 150);
        // Add exceeding limit, should be trimmed to 50.
        let b = tree.add_sstable(0, 100);
        assert_eq!(b, 50);
        // Level 0 now full.
        assert_eq!(tree.add_sstable(0, 10), 0);
        // Level 1: request larger than target, trimmed.
        let c = tree.add_sstable(1, 2000);
        assert_eq!(c, 1000);
        // Verify totals.
        assert_eq!(tree.total_size(), 150 + 50 + 1000);
    }

    #[test]
    #[should_panic(expected = "level index out of bounds")]
    fn test_invalid_level() {
        let mut tree = LSMTree::new(1, 100, 2);
        tree.add_sstable(5, 10);
    }

    #[test]
    fn test_zero_remaining_space() {
        let mut tree = LSMTree::new(1, 10, 2);
        let a = tree.add_sstable(0, 10);
        assert_eq!(a, 10);
        // Now level 0 is full; any further addition yields size 0.
        let b = tree.add_sstable(0, 5);
        assert_eq!(b, 0);
        assert_eq!(tree.sstable_count(0), 1);
    }
}