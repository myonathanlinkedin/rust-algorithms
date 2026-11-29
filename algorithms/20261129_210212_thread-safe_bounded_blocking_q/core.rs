use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex};

/// A thread‑safe bounded blocking queue.
///
/// The queue blocks on `push` when it is full and on `pop` when it is empty.
/// It is safe to share between threads via `Arc`.
#[derive(Clone, Debug)]
pub struct BoundedQueue<T> {
    pub inner: Arc<Inner<T>>,

}

#[derive(Debug)]
pub struct Inner<T> {
    pub mutex: Mutex<VecDeque<T>>,
    pub capacity: usize,
    pub not_full: Condvar,
    pub not_empty: Condvar,

}

impl<T> BoundedQueue<T> {
    /// Creates a new queue with the given capacity.
    ///
    /// # Panics
    ///
    /// Panics if `capacity` is zero.
    pub fn new(capacity: usize) -> Self {
        assert!(capacity > 0, "capacity must be greater than zero");
        let inner = Inner {
            mutex: Mutex::new(VecDeque::with_capacity(capacity)),
            capacity,
            not_full: Condvar::new(),
            not_empty: Condvar::new(),
        };
        BoundedQueue {
            inner: Arc::new(inner),
        }
    }

    /// Pushes an element into the queue, blocking if the queue is full.
    pub fn push(&self, item: T) {
        let mut guard = self.inner.mutex.lock().unwrap();
        while guard.len() == self.inner.capacity {
            guard = self.inner.not_full.wait(guard).unwrap();
        }
        guard.push_back(item);
        // Wake one consumer that might be waiting.
        self.inner.not_empty.notify_one();
    }

    /// Attempts to push an element without blocking.
    ///
    /// Returns `Ok(())` on success, or `Err(item)` if the queue is full.
    pub fn try_push(&self, item: T) -> Result<(), T> {
        let mut guard = self.inner.mutex.lock().unwrap();
        if guard.len() == self.inner.capacity {
            Err(item)
        } else {
            guard.push_back(item);
            self.inner.not_empty.notify_one();
            Ok(())
        }
    }

    /// Pops an element from the queue, blocking if the queue is empty.
    pub fn pop(&self) -> T {
        let mut guard = self.inner.mutex.lock().unwrap();
        while guard.is_empty() {
            guard = self.inner.not_empty.wait(guard).unwrap();
        }
        let item = guard.pop_front().expect("queue not empty after wait");
        // Wake one producer that might be waiting.
        self.inner.not_full.notify_one();
        item
    }

    /// Attempts to pop an element without blocking.
    ///
    /// Returns `Some(item)` if the queue is non‑empty, otherwise `None`.
    pub fn try_pop(&self) -> Option<T> {
        let mut guard = self.inner.mutex.lock().unwrap();
        let opt = guard.pop_front();
        if opt.is_some() {
            self.inner.not_full.notify_one();
        }
        opt
    }

    /// Returns the current number of elements in the queue.
    pub fn len(&self) -> usize {
        let guard = self.inner.mutex.lock().unwrap();
        guard.len()
    }

    /// Returns the configured capacity of the queue.
    pub fn capacity(&self) -> usize {
        self.inner.capacity
    }
}