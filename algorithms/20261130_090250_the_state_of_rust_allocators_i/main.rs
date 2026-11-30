mod core;
use core::allocator::Arena;

fn main() {
    // Simple runtime sanity checks (outside of #[test] harness).
    let mut arena = Arena::new();
    let h_a = arena.allocate(100u32);
    let h_b = arena.allocate(200u32);
    assert_eq!(*arena.get(h_a), 100);
    assert_eq!(*arena.get(h_b), 200);
    arena.deallocate(h_a);
    assert_eq!(arena.len(), 1);
    let h_c = arena.allocate(300u32);
    // h_c should reuse the freed slot (LIFO free list).
    assert_eq!(h_c, h_a);
    assert_eq!(*arena.get(h_c), 300);
    // Ensure capacity reflects total slots ever created.
    assert_eq!(arena.capacity(), 2);
    println!("All runtime assertions passed.");
}

#[cfg(test)]
mod integration_tests {
    use super::*;

    #[test]
    fn stress_many_allocations() {
        let mut arena = Arena::new();
        let mut handles = Vec::new();

        // Allocate 10,000 integers.
        for i in 0..10_000usize {
            let h = arena.allocate(i as u64);
            handles.push(h);
        }
        assert_eq!(arena.len(), 10_000);
        // Verify a few random accesses.
        assert_eq!(*arena.get(handles[0]), 0);
        assert_eq!(*arena.get(handles[9999]), 9_999);

        // Deallocate even indices.
        for (idx, &h) in handles.iter().enumerate() {
            if idx % 2 == 0 {
                arena.deallocate(h);
            }
        }
        assert_eq!(arena.len(), 5_000);

        // Allocate again and ensure reuse.
        for i in 0..5_000usize {
            let h = arena.allocate((i + 100_000) as u64);
            // The new handle should be one of the previously freed slots.
            assert!(handles.contains(&h));
            assert_eq!(*arena.get(h), (i + 100_000) as u64);
        }
        assert_eq!(arena.len(), 10_000);
    }

    #[test]
    fn zero_sized_type_handling() {
        #[derive(Debug, PartialEq, Eq)]
        struct Zst;
        let mut arena = Arena::new();
        let h1 = arena.allocate(Zst);
        let h2 = arena.allocate(Zst);
        assert_eq!(arena.get(h1), &Zst);
        assert_eq!(arena.get(h2), &Zst);
        arena.deallocate(h1);
        arena.deallocate(h2);
        assert!(arena.is_empty());
    }
}