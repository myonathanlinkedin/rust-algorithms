use std::fmt;

/// A simple deterministic 256‑bit hash function based solely on the standard library.
/// It is **not** cryptographically secure but suffices for algorithmic demonstration.
pub fn hash(data: &[u8]) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (i, byte) in data.iter().enumerate() {
        let idx = i % 32;
        out[idx] = out[idx].wrapping_add(byte.wrapping_add(i as u8));
    }
    out
}

/// Concatenates two 256‑bit hashes and hashes the result.
pub fn hash_pair(left: &[u8; 32], right: &[u8; 32]) -> [u8; 32] {
    let mut combined = [0u8; 64];
    combined[..32].copy_from_slice(left);
    combined[32..].copy_from_slice(right);
    hash(&combined)
}

/// Represents a Merkle tree built over arbitrary byte slices.
#[derive(Debug, Clone, PartialEq)]
pub struct MerkleTree {
    /// Bottom layer (leaf hashes).
    pub leaves: Vec<[u8; 32]>,
    /// All layers, where `layers[0]` == `leaves`. Each subsequent layer contains parent hashes.
    pub layers: Vec<Vec<[u8; 32]>>,

}

impl MerkleTree {
    /// Constructs a Merkle tree from a slice of leaf data.
    ///
    /// # Panics
    ///
    /// Panics if any leaf data slice is empty – an empty leaf is allowed, but the slice
    /// itself must be present. The function never panics for an empty vector of leaves.
    pub fn new(data: &[Vec<u8>]) -> Self {
        let mut leaves = Vec::with_capacity(data.len());
        for d in data.iter() {
            leaves.push(hash(d));
        }
        let mut layers = Vec::new();
        layers.push(leaves.clone());

        // Build parent layers until a single root remains.
        while layers.last().unwrap().len() > 1 {
            let prev = layers.last().unwrap();
            let mut next = Vec::with_capacity((prev.len() + 1) / 2);
            let mut i = 0usize;
            while i < prev.len() {
                let left = &prev[i];
                let right = if i + 1 < prev.len() {
                    &prev[i + 1]
                } else {
                    // Duplicate the last node when the count is odd.
                    left
                };
                next.push(hash_pair(left, right));
                i += 2;
            }
            layers.push(next);
        }

        MerkleTree { leaves, layers }
    }

    /// Returns the Merkle root, or `None` for an empty tree.
    pub fn root(&self) -> Option<[u8; 32]> {
        self.layers.last().and_then(|v| v.first().cloned())
    }

    /// Generates a Merkle proof for the leaf at `leaf_index`.
    ///
    /// The proof is a vector of sibling hashes from the leaf level up to (but not
    /// including) the root. Returns `None` if `leaf_index` is out of bounds.
    pub fn gen_proof(&self, leaf_index: usize) -> Option<Vec<[u8; 32]>> {
        if leaf_index >= self.leaves.len() {
            return None;
        }
        let mut proof = Vec::new();
        let mut idx = leaf_index;
        for layer in &self.layers[..self.layers.len() - 1] {
            let sibling_idx = if idx % 2 == 0 { idx + 1 } else { idx - 1 };
            let sibling = if sibling_idx < layer.len() {
                layer[sibling_idx]
            } else {
                // When the node is the odd one out, its sibling is itself.
                layer[idx]
            };
            proof.push(sibling);
            idx /= 2;
        }
        Some(proof)
    }

    /// Verifies a Merkle proof against a given `root`.
    ///
    /// `leaf` is the original data, `leaf_index` its position, `proof` the sibling
    /// hashes produced by `gen_proof`, and `root` the expected Merkle root.
    pub fn verify_proof(
        leaf: &[u8],
        leaf_index: usize,
        proof: &[[u8; 32]],
        root: &[u8; 32],
    ) -> bool {
        if proof.is_empty() && leaf_index != 0 {
            // Empty proof can only be valid for a single‑leaf tree.
            return false;
        }
        let mut computed = hash(leaf);
        let mut idx = leaf_index;
        for sibling in proof.iter() {
            if idx % 2 == 0 {
                computed = hash_pair(&computed, sibling);
            } else {
                computed = hash_pair(sibling, &computed);
            }
            idx /= 2;
        }
        &computed == root
    }
}

// Implement Display for nicer debugging (optional, not required by tests).
impl fmt::Display for MerkleTree {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "MerkleTree (root: {:x?})", self.root().unwrap_or([0u8; 32]))
    }
}