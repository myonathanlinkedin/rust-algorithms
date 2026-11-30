pub mod allocator {
    use std::fmt::Debug;

    /// A simple arena allocator that stores objects of type `T` and returns
    /// a lightweight handle (`usize`) to each allocated object.
    ///
    /// # Invariants
    /// * `storage.len()` is the total number of slots ever created.
    /// * Each slot is either `Some(T)` (occupied) or `None` (free).
    /// * Handles are stable indices; they remain valid until the corresponding
    ///   slot is deallocated.
    /// * Allocation runs in amortized O(1) time; deallocation is O(1).
    /// * Space usage is O(n) where n is the number of allocated objects plus
    ///   any freed slots that have not been reclaimed.
    #[derive(Debug)]
    pub struct Arena<T> {
        pub storage: Vec<Option<T>>,
        pub free_list: Vec<usize>, // stack of free slot indices

    }

    impl<T> Arena<T> {
        /// Creates a new, empty arena.
        pub fn new() -> Self {
            Arena {
                storage: Vec::new(),
                free_list: Vec::new(),
            }
        }

        /// Allocates `value` in the arena and returns a handle.
        ///
        /// # Complexity
        /// Amortized O(1). If a previously freed slot exists, it is reused;
        /// otherwise the storage vector grows.
        pub fn allocate(&mut self, value: T) -> usize {
            if let Some(idx) = self.free_list.pop() {
                // Reuse a freed slot.
                self.storage[idx] = Some(value);
                idx
            } else {
                // Append a new slot.
                self.storage.push(Some(value));
                self.storage.len() - 1
            }
        }

        /// Deallocates the object at `handle`. Panics if the handle is invalid
        /// or the slot is already free.
        ///
        /// # Complexity
        /// O(1)
        pub fn deallocate(&mut self, handle: usize) {
            assert!(handle < self.storage.len(), "invalid handle");
            let slot = &mut self.storage[handle];
            assert!(slot.is_some(), "double free detected");
            *slot = None;
            self.free_list.push(handle);
        }

        /// Returns an immutable reference to the object at `handle`.
        ///
        /// # Panics
        /// Panics if the handle is invalid or the slot is free.
        pub fn get(&self, handle: usize) -> &T {
            assert!(handle < self.storage.len(), "invalid handle");
            self.storage[handle]
                .as_ref()
                .expect("attempted to access freed slot")
        }

        /// Returns a mutable reference to the object at `handle`.
        ///
        /// # Panics
        /// Panics if the handle is invalid or the slot is free.
        pub fn get_mut(&mut self, handle: usize) -> &mut T {
            assert!(handle < self.storage.len(), "invalid handle");
            self.storage[handle]
                .as_mut()
                .expect("attempted to access freed slot")
        }

        /// Returns the total number of slots ever created (including freed ones).
        pub fn capacity(&self) -> usize {
            self.storage.len()
        }

        /// Returns the number of currently allocated objects.
        pub fn len(&self) -> usize {
            self.storage.iter().filter(|s| s.is_some()).count()
        }

        /// Returns true if there are no allocated objects.
        pub fn is_empty(&self) -> bool {
            self.len() == 0
        }
    }

    #[cfg(test)]
    mod tests {
        use super::Arena;

        #[test]
        fn basic_allocation_and_access() {
            let mut arena = Arena::new();
            let h1 = arena.allocate(10);
            let h2 = arena.allocate(20);
            assert_eq!(*arena.get(h1), 10);
            assert_eq!(*arena.get(h2), 20);
            *arena.get_mut(h1) = 15;
            assert_eq!(*arena.get(h1), 15);
        }

        #[test]
        fn deallocation_and_reuse() {
            let mut arena = Arena::new();
            let h1 = arena.allocate(String::from("first"));
            let h2 = arena.allocate(String::from("second"));
            arena.deallocate(h1);
            assert_eq!(arena.len(), 1);
            // Reuse the freed slot.
            let h3 = arena.allocate(String::from("third"));
            // h3 should be equal to h1 because the free list is LIFO.
            assert_eq!(h3, h1);
            assert_eq!(arena.get(h3), "third");
            assert_eq!(arena.get(h2), "second");
        }

        #[test]
        #[should_panic(expected = "invalid handle")]
        fn invalid_get_panics() {
            let arena: Arena<i32> = Arena::new();
            arena.get(0);
        }

        #[test]
        #[should_panic(expected = "double free detected")]
        fn double_free_panics() {
            let mut arena = Arena::new();
            let h = arena.allocate(42);
            arena.deallocate(h);
            arena.deallocate(h); // second free should panic
        }
    }
}