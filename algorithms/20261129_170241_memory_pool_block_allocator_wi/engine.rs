use crate::types::{MemoryPool, BlockHandle};

impl MemoryPool {
    /// Create a new memory pool.
    /// * `block_size` – size of each block in bytes.
    /// * `capacity` – total number of blocks.
    pub fn new(block_size: usize, capacity: usize) -> Self {
        let total = block_size
            .checked_mul(capacity)
            .expect("block size * capacity overflow");
        let storage = vec![0u8; total];
        let mut free_list = Vec::with_capacity(capacity);
        // Initialise free list (LIFO order for O(1) allocate/deallocate)
        for i in (0..capacity).rev() {
            free_list.push(i);
        }
        MemoryPool {
            block_size,
            capacity,
            storage,
            free_list,
        }
    }

    /// Allocate a block, returning a handle if a free block exists.
    pub fn allocate(&mut self) -> Option<BlockHandle> {
        self.free_list.pop().map(|idx| BlockHandle { index: idx })
    }

    /// Return a previously allocated block to the pool.
    /// Invalid handles are silently ignored to keep the API simple.
    pub fn deallocate(&mut self, handle: BlockHandle) {
        if handle.index < self.capacity {
            self.free_list.push(handle.index);
        }
    }

    /// Write data into the block referenced by `handle`.
    /// Returns an error if the handle is invalid or data exceeds block size.
    pub fn write(&mut self, handle: &BlockHandle, data: &[u8]) -> Result<(), &'static str> {
        if handle.index >= self.capacity {
            return Err("invalid block handle");
        }
        if data.len() > self.block_size {
            return Err("data exceeds block size");
        }
        let start = self.offset(handle.index);
        let end = start + self.block_size;
        // Zero the whole block first (deterministic state)
        for byte in &mut self.storage[start..end] {
            *byte = 0;
        }
        self.storage[start..start + data.len()].copy_from_slice(data);
        Ok(())
    }

    /// Read the entire contents of the block referenced by `handle`.
    pub fn read(&self, handle: &BlockHandle) -> Result<Vec<u8>, &'static str> {
        if handle.index >= self.capacity {
            return Err("invalid block handle");
        }
        let start = self.offset(handle.index);
        let end = start + self.block_size;
        Ok(self.storage[start..end].to_vec())
    }

    /// Number of currently free blocks.
    pub fn free_count(&self) -> usize {
        self.free_list.len()
    }

    fn offset(&self, index: usize) -> usize {
        index * self.block_size
    }
}