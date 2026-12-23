mod core;
use core::TopKSelector;

fn main() {
    // Simple sanity checks executed at program start.
    let selector = TopKSelector::new(3, 8, 0);
    let data = vec![5, 1, 9, 3, 7, 2, 8, 6, 4];
    let top = selector.select(&data);
    assert_eq!(top, vec![9, 8, 7]);

    // Edge case: k larger than data length.
    let selector2 = TopKSelector::new(15, 4, 4);
    let top2 = selector2.select(&data);
    let mut expected = data.clone();
    expected.sort_unstable_by(|a, b| b.cmp(a));
    assert_eq!(top2, expected);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_input() {
        let selector = TopKSelector::new(5, 16, 0);
        let data: Vec<u32> = vec![];
        let result = selector.select(&data);
        assert!(result.is_empty());
    }

    #[test]
    fn k_equals_one() {
        let selector = TopKSelector::new(1, 8, 0);
        let data = vec![10, 20, 5, 30];
        let result = selector.select(&data);
        assert_eq!(result, vec![30]);
    }

    #[test]
    fn block_size_manual() {
        let selector = TopKSelector::new(2, 8, 3);
        let data = vec![4, 1, 7, 3, 9, 2];
        // Blocks: [4,1,7] -> top‑4 (2*k) = [7,4,1]; [3,9,2] -> [9,3,2]
        // Merged top‑2 = [9,7]
        let result = selector.select(&data);
        assert_eq!(result, vec![9, 7]);
    }

    #[test]
    fn auto_block_size() {
        let selector = TopKSelector::new(3, 5, 0);
        // vector_width=5 -> next power of two = 8, but data len = 6 -> block size = 6
        let data = vec![1, 2, 3, 4, 5, 6];
        let result = selector.select(&data);
        assert_eq!(result, vec![6, 5, 4]);
    }

    #[test]
    fn compare_with_full_sort() {
        let selector = TopKSelector::new(4, 4, 0);
        let mut data: Vec<i64> = (0..1000).rev().collect(); // descending already
        // Shuffle a bit to avoid trivial ordering.
        data.swap(10, 500);
        data.swap(200, 700);
        let approx = selector.select(&data);
        let mut expected = data.clone();
        expected.sort_unstable_by(|a, b| b.cmp(a));
        expected.truncate(4);
        assert_eq!(approx, expected);
    }

    #[test]
    fn large_k_small_data() {
        let selector = TopKSelector::new(50, 8, 0);
        let data = vec![3, 1, 4, 1, 5];
        let result = selector.select(&data);
        let mut expected = data.clone();
        expected.sort_unstable_by(|a, b| b.cmp(a));
        assert_eq!(result, expected);
    }
}