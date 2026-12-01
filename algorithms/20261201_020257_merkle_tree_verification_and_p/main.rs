mod core;
use core::{MerkleTree, hash};

fn main() {
    // Simple sanity checks executed at runtime.
    let data = vec![
        b"apple".to_vec(),
        b"banana".to_vec(),
        b"cherry".to_vec(),
        b"date".to_vec(),
    ];
    let tree = MerkleTree::new(&data);
    let root = tree.root().expect("tree must have a root");
    // Verify each leaf's proof.
    for (i, leaf) in data.iter().enumerate() {
        let proof = tree.gen_proof(i).expect("proof must exist");
        assert!(MerkleTree::verify_proof(leaf, i, &proof, &root));
    }
    // Tamper with a leaf and ensure verification fails.
    let bad_leaf = b"apricot";
    let proof = tree.gen_proof(0).unwrap();
    assert!(!MerkleTree::verify_proof(bad_leaf, 0, &proof, &root));
}

// Unit tests
#[cfg(test)]
mod tests {
    use super::*;
    use core::MerkleTree;

    #[test]
    fn empty_tree_has_no_root() {
        let tree = MerkleTree::new(&[]);
        assert!(tree.root().is_none());
        assert!(tree.gen_proof(0).is_none());
    }

    #[test]
    fn single_leaf_tree() {
        let data = vec![b"only".to_vec()];
        let tree = MerkleTree::new(&data);
        let root = tree.root().unwrap();
        // Proof for the sole leaf should be empty.
        let proof = tree.gen_proof(0).unwrap();
        assert!(proof.is_empty());
        assert!(MerkleTree::verify_proof(&data[0], 0, &proof, &root));
    }

    #[test]
    fn multiple_leaves_proof_correctness() {
        let data = vec![
            b"a".to_vec(),
            b"b".to_vec(),
            b"c".to_vec(),
            b"d".to_vec(),
            b"e".to_vec(),
        ];
        let tree = MerkleTree::new(&data);
        let root = tree.root().unwrap();
        for i in 0..data.len() {
            let proof = tree.gen_proof(i).unwrap();
            assert!(MerkleTree::verify_proof(&data[i], i, &proof, &root));
        }
    }

    #[test]
    fn proof_fails_on_modified_leaf() {
        let data = vec![b"x".to_vec(), b"y".to_vec()];
        let tree = MerkleTree::new(&data);
        let root = tree.root().unwrap();
        let proof = tree.gen_proof(1).unwrap();
        let mut bad = data[1].clone();
        bad[0] = b'z';
        assert!(!MerkleTree::verify_proof(&bad, 1, &proof, &root));
    }

    #[test]
    fn proof_fails_on_modified_sibling() {
        let data = vec![b"foo".to_vec(), b"bar".to_vec()];
        let tree = MerkleTree::new(&data);
        let root = tree.root().unwrap();
        let mut proof = tree.gen_proof(0).unwrap();
        // Corrupt the sibling hash.
        proof[0][0] ^= 0xFF;
        assert!(!MerkleTree::verify_proof(&data[0], 0, &proof, &root));
    }

    #[test]
    fn odd_number_of_leaves_duplicate_last_node() {
        let data = vec![b"1".to_vec(), b"2".to_vec(), b"3".to_vec()];
        let tree = MerkleTree::new(&data);
        let root = tree.root().unwrap();
        // Verify that the proof for the last leaf (index 2) works even though it was duplicated.
        let proof = tree.gen_proof(2).unwrap();
        assert!(MerkleTree::verify_proof(&data[2], 2, &proof, &root));
    }

    #[test]
    fn deterministic_hash_consistency() {
        let a = b"test".to_vec();
        let b = b"test".to_vec();
        assert_eq!(hash(&a), hash(&b));
    }
}