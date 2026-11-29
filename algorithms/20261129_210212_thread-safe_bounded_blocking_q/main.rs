use std::sync::Mutex;

mod core;
use core::BoundedQueue;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

fn test_single_thread() {
    let q = BoundedQueue::new(2);
    q.push(10);
    q.push(20);
    assert_eq!(q.len(), 2);
    assert_eq!(q.pop(), 10);
    assert_eq!(q.pop(), 20);
    assert_eq!(q.len(), 0);
}

fn test_try_operations() {
    let q = BoundedQueue::new(1);
    assert!(q.try_push(5).is_ok());
    assert!(q.try_push(6).is_err()); // full
    assert_eq!(q.try_pop(), Some(5));
    assert_eq!(q.try_pop(), None); // empty
}

fn test_multi_producer_consumer() {
    const ITEMS: usize = 1000;
    const CAP: usize = 10;
    let queue = Arc::new(BoundedQueue::new(CAP));

    // Producer threads
    let mut producers = Vec::new();
    for id in 0..4 {
        let q = queue.clone();
        producers.push(thread::spawn(move || {
            for i in 0..(ITEMS / 4) {
                q.push(id * (ITEMS / 4) + i);
            }
        }));
    }

    // Consumer threads
    let mut consumers = Vec::new();
    let results = Arc::new(Mutex::new(Vec::with_capacity(ITEMS)));
    for _ in 0..4 {
        let q = queue.clone();
        let res = results.clone();
        consumers.push(thread::spawn(move || {
            loop {
                // Try to pop; break when all items have been collected.
                let item_opt = {
                    // Scope the lock to avoid holding it while pushing to results.
                    let guard = q.try_pop();
                    guard
                };
                match item_opt {
                    Some(v) => {
                        let mut vec = res.lock().unwrap();
                        vec.push(v);
                        if vec.len() == ITEMS {
                            break;
                        }
                    }
                    None => {
                        // Small pause to reduce busy‑waiting.
                        thread::yield_now();
                    }
                }
            }
        }));
    }

    for p in producers {
        p.join().unwrap();
    }
    for c in consumers {
        c.join().unwrap();
    }

    let collected = results.lock().unwrap();
    assert_eq!(collected.len(), ITEMS);
    // Verify that each expected value appears exactly once.
    let mut sorted = collected.clone();
    sorted.sort_unstable();
    for (i, v) in sorted.iter().enumerate() {
        assert_eq!(*v, i);
    }
}

fn test_blocking_behavior() {
    let q = Arc::new(BoundedQueue::new(1));

    // Consumer that starts first and should block until producer pushes.
    let q_cons = q.clone();
    let consumer = thread::spawn(move || {
        // Should block for ~100ms.
        let start = std::time::Instant::now();
        let val = q_cons.pop();
        let elapsed = start.elapsed();
        assert!(elapsed >= Duration::from_millis(80));
        assert_eq!(val, 42);
    });

    // Give the consumer a moment to block.
    thread::sleep(Duration::from_millis(100));

    // Producer pushes after the consumer is already waiting.
    q.push(42);

    consumer.join().unwrap();
}

fn main() {
    // Run all verification scenarios.
    test_single_thread();
    test_try_operations();
    test_multi_producer_consumer();
    test_blocking_behavior();

    // Simple demonstration (non‑blocking).
    let demo = BoundedQueue::new(3);
    demo.push("a");
    demo.push("b");
    assert_eq!(demo.pop(), "a");
    assert_eq!(demo.try_pop(), Some("b"));
    assert_eq!(demo.try_pop(), None);
}