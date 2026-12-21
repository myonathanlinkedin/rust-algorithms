pub struct Kernel {
    pub name: String,
    pub thread_count: usize,
    // The operation receives the whole mutable slice and the current thread index.
    pub operation: Box<dyn Fn(&mut [f32], usize) + Send + Sync>,

}

impl Kernel {
    /// Returns the kernel's logical name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the number of logical threads this kernel expects to run.
    pub fn thread_count(&self) -> usize {
        self.thread_count
    }

    /// Verify that the kernel can safely operate on a buffer of length `data_len`.
    ///
    /// The only safety guarantee we can check without inspecting the closure is that
    /// the buffer is at least as large as the declared thread count.
    pub fn verify(&self, data_len: usize) -> bool {
        data_len >= self.thread_count
    }

    /// Launch the kernel on the provided mutable slice.
    ///
    /// # Panics
    ///
    /// Panics if `data.len()` is smaller than the kernel's thread count.
    pub fn launch(&self, data: &mut [f32]) {
        assert!(
            data.len() >= self.thread_count,
            "Kernel '{}' requires at least {} elements, but buffer has {}",
            self.name,
            self.thread_count,
            data.len()
        );
        for idx in 0..self.thread_count {
            (self.operation)(data, idx);
        }
    }
}

/// Construct a simple element‑wise addition kernel.
///
/// Each logical thread `i` adds `value` to `data[i]`.
///
/// # Arguments
///
/// * `name` – Identifier for the kernel (useful for debugging).
/// * `thread_count` – Number of logical threads the kernel will spawn.
/// * `value` – The constant to add to each element.
///
/// # Returns
///
/// A `Kernel` ready to be verified and launched.
pub fn create_add_kernel(name: &str, thread_count: usize, value: f32) -> Kernel {
    let op = move |buf: &mut [f32], idx: usize| {
        // SAFETY: `idx` is guaranteed to be < thread_count, and `launch` checks that
        // the buffer length is at least `thread_count`.
        buf[idx] += value;
    };
    Kernel {
        name: name.to_string(),
        thread_count,
        operation: Box::new(op),
    }
}