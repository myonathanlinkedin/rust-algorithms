use std::cmp::Reverse;

/// A selector that approximates the top‑k elements of a slice using a
/// multi‑stage algorithm that is aware of a vector processor's width.
///
/// The algorithm works in two stages:
/// 1. The input slice is divided into blocks of `block_size`.  
///    For each block we compute a *local* top‑m list, where `m = 2 * k`.
/// 2. All local lists are concatenated and a final top‑k selection is
///    performed on the merged list.
///
/// The block size can be chosen manually or derived from the hardware
/// vector width via `optimal_block_size`.
#[derive(Debug, Clone, PartialEq)]
pub struct TopKSelector {
    /// Desired number of global top elements.
    pub k: usize,
    /// Width of the vector unit (e.g., number of SIMD lanes).
    pub vector_width: usize,
    /// Block size used for the first stage. If zero, it will be
    /// automatically computed from `vector_width` and the input length.
    pub block_size: usize,

}

impl TopKSelector {
    /// Creates a new selector with the given parameters.
    ///
    /// * `k` – number of elements to return (must be > 0).
    /// * `vector_width` – hardware vector width (must be > 0).
    /// * `block_size` – optional block size; use `0` for auto‑selection.
    pub fn new(k: usize, vector_width: usize, block_size: usize) -> Self {
        assert!(k > 0, "k must be positive");
        assert!(vector_width > 0, "vector_width must be positive");
        Self {
            k,
            vector_width,
            block_size,
        }
    }

    /// Returns an optimal block size based on the vector width and the
    /// length of the data slice. The heuristic chooses the smallest
    /// power‑of‑two that is at least `vector_width` and does not exceed
    /// `data_len`. If `data_len` is smaller than `vector_width`, the
    /// block size equals `data_len`.
    pub fn optimal_block_size(&self, data_len: usize) -> usize {
        if data_len == 0 {
            return 0;
        }
        let mut size = self.vector_width.max(1);
        // Round up to the next power of two.
        size = size.next_power_of_two();
        // Clamp to the data length.
        size.min(data_len)
    }

    /// Public entry point: compute an approximate top‑k list for `data`.
    ///
    /// The result is sorted in descending order (largest first). The
    /// algorithm never mutates the input slice.
    pub fn select<T>(&self, data: &[T]) -> Vec<T>
    where
        T: Ord + Clone,
    {
        if data.is_empty() {
            return Vec::new();
        }
        let block_sz = if self.block_size == 0 {
            self.optimal_block_size(data.len())
        } else {
            self.block_size.min(data.len())
        };
        self.multi_stage_top_k(data, block_sz)
    }

    /// Internal implementation of the two‑stage selection.
    fn multi_stage_top_k<T>(&self, data: &[T], block_sz: usize) -> Vec<T>
    where
        T: Ord + Clone,
    {
        // Stage 1 – local top‑m per block.
        let local_k = self.k.saturating_mul(2).max(1);
        let mut locals: Vec<T> = Vec::with_capacity(data.len().min(local_k * (data.len() / block_sz + 1)));

        let mut start = 0usize;
        while start < data.len() {
            let end = (start + block_sz).min(data.len());
            let chunk = &data[start..end];
            let mut top = local_top_k(chunk, local_k);
            locals.append(&mut top);
            start = end;
        }

        // Stage 2 – final top‑k from the merged locals.
        final_top_k(&locals, self.k)
    }
}

/// Compute the top `k` elements of `slice` (descending order) using a
/// simple sort‑based method. `k` may be larger than `slice.len()`.
pub fn final_top_k<T>(slice: &[T], k: usize) -> Vec<T>
where
    T: Ord + Clone,
{
    let mut v: Vec<T> = slice.to_vec();
    v.sort_unstable_by(|a, b| b.cmp(a)); // descending
    v.truncate(k);
    v
}

/// Compute the top `k` elements of a single chunk. The function sorts
/// the chunk in descending order and keeps the first `k` items.
pub fn local_top_k<T>(chunk: &[T], k: usize) -> Vec<T>
where
    T: Ord + Clone,
{
    let mut v: Vec<T> = chunk.to_vec();
    v.sort_unstable_by(|a, b| b.cmp(a)); // descending
    v.truncate(k);
    v
}