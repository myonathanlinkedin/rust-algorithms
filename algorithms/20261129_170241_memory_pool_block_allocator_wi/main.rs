mod types;
mod engine;

use crate::types::{MemoryPool, BlockHandle};

fn main() {
    // Create a pool of 4 blocks, each 8 bytes.
    let mut pool = MemoryPool::new(8, 4);
    assert_eq!(pool.free_count(), 4);

    // Allocate two blocks.
    let h1 = pool.allocate().expect("first allocation");
    assert_eq!(pool.free_count(), 3);
    let h2 = pool.allocate().expect("second allocation");
    assert_eq!(pool.free_count(), 2);

    // Write and read back data.
    let data = [1u8, 2, 3, 4];
    pool.write(&h1, &data).expect("write succeeds");
    let read_back = pool.read(&h1).expect("read succeeds");
    assert_eq!(&read_back[0..data.len()], &data);

    // Deallocate first block and allocate again (should reuse same index).
    pool.deallocate(h1.clone());
    assert_eq!(pool.free_count(), 3);
    let h3 = pool.allocate().expect("reuse block");
    assert_eq!(h3, h1); // LIFO free list gives the same block back.

    // Verify that the block still contains previous data (we only zero on write).
    let read_after = pool.read(&h3).expect("read after reuse");
    assert_eq!(&read_after[0..data.len()], &data);

    // Overwrite with new data.
    let new_data = [9u8, 8, 7];
    pool.write(&h3, &new_data).expect("overwrite succeeds");
    let read_new = pool.read(&h3).expect("read new data");
    assert_eq!(&read_new[0..new_data.len()], &new_data);

    // Exhaust the pool.
    let h4 = pool.allocate().expect("fourth block");
    let h5 = pool.allocate().expect("fifth block");
    assert!(pool.allocate().is_none(), "no blocks left");

    // Attempt to write data larger than block size.
    let oversized = vec![0u8; 20];
    let h6 = pool.allocate().expect("allocate for oversized test");
    assert!(
        pool.write(&h6, &oversized).is_err(),
        "write should reject oversized data"
    );

    // Deallocate all allocated handles.
    pool.deallocate(h2);
    pool.deallocate(h3);
    pool.deallocate(h4);
    pool.deallocate(h5);
    pool.deallocate(h6);
    assert_eq!(pool.free_count(), 4);

    // Double free is tolerated (no panic), free count may exceed capacity.
    pool.deallocate(h1);
    println!("All assertions passed.");
}