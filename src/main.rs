use sha2::{Digest, Sha256};
use std::fmt::{Debug, Display};

#[derive(Debug, Clone)]
struct MerkleNode {
    hash: String,
    left: Option<Box<MerkleNode>>,
    right: Option<Box<MerkleNode>>,
}

impl MerkleNode {
    fn new(hash: String) -> Self {
        MerkleNode {
            hash,
            left: None,
            right: None,
        }
    }

    fn new_parent(left: MerkleNode, right: MerkleNode) -> Self {
        let combined = format!("{}{}", left.hash, right.hash);
        let parent_hash = hash(combined);
        MerkleNode {
            hash: parent_hash,
            left: Some(Box::new(left)),
            right: Some(Box::new(right)),
        }
    }
}

#[derive(Debug)]
struct MerkleTree {
    root: Option<Box<MerkleNode>>,
}

impl MerkleTree {
    fn new() -> Self {
        MerkleTree { root: None }
    }

    // Build the entire Merkle Tree
    fn build<T: AsRef<[u8]> + Clone + Display + Debug>(&mut self, data: Vec<T>) {
        if data.is_empty() {
            println!("No data provided.");
            return;
        }

        // 1. Hash all leaves
        let mut nodes: Vec<MerkleNode> =
            data.into_iter().map(|d| MerkleNode::new(hash(d))).collect();

        // 2. If odd number of leaves → duplicate last
        if nodes.len() % 2 != 0 {
            nodes.push(nodes[nodes.len() - 1].clone());
        }

        // 3. Keep building levels until single node remains
        while nodes.len() > 1 {
            let mut next_level: Vec<MerkleNode> = vec![];

            let mut i = 0;
            while i < nodes.len() {
                let left = nodes[i].clone();
                let right = nodes[i + 1].clone();

                let parent = MerkleNode::new_parent(left, right);
                next_level.push(parent);

                i += 2;
            }

            // If level is odd again, duplicate last
            if next_level.len() % 2 != 0 && next_level.len() > 1 {
                next_level.push(next_level[next_level.len() - 1].clone());
            }

            nodes = next_level;
        }

        // 4. Final node is root
        self.root = Some(Box::new(nodes.remove(0)));

        println!("Merkle Tree built successfully.");
    }

    // ---------------------------------------------------
    // SKELETON FUNCTIONS (You will implement them)
    // ---------------------------------------------------

    fn find_root(&self) -> Option<String> {
        // TODO: return root hash
        None
    }

    fn find_proof(&self, _leaf_data: String) -> Vec<String> {
        // TODO: construct merkle proof (siblings + direction)
        vec![]
    }

    fn verify(&self, _leaf_data: String, _proof: Vec<String>) -> bool {
        // TODO: implement verification logic
        false
    }
}

// ---------------------------------------------------
// HASH FUNCTION
// ---------------------------------------------------

fn hash<T: AsRef<[u8]>>(data: T) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    format!("{:x}", hasher.finalize())
}

// ---------------------------------------------------
// MAIN (for testing)
// ---------------------------------------------------

fn main() {
    let data = vec![
        "A".to_string(),
        "B".to_string(),
        "C".to_string(),
        "D".to_string(),
    ];

    let mut tree = MerkleTree::new();
    tree.build(data);

    println!("Root: {:#?}", tree.root);
}
