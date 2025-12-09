use sha2::{Digest, Sha256};
use std::cmp::min;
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
    leaves: Vec<String>, // store hashed leaves
}

impl MerkleTree {
    fn new() -> Self {
        MerkleTree {
            root: None,
            leaves: vec![],
        }
    }

    fn build<T: AsRef<[u8]> + Clone + Display + Debug>(&mut self, data: Vec<T>) {
        if data.is_empty() {
            println!("No data provided.");
            return;
        }

        // Hash leaves
        self.leaves = data.into_iter().map(|d| hash(d)).collect();

        let mut nodes: Vec<MerkleNode> = self.leaves.iter().cloned().map(MerkleNode::new).collect();

        if nodes.len() % 2 != 0 {
            nodes.push(nodes[nodes.len() - 1].clone());
        }

        while nodes.len() > 1 {
            let mut next_level = vec![];

            let mut i = 0;
            while i < nodes.len() {
                let left = nodes[i].clone();
                let right = nodes[i + 1].clone();
                next_level.push(MerkleNode::new_parent(left, right));
                i += 2;
            }

            if next_level.len() % 2 != 0 && next_level.len() > 1 {
                next_level.push(next_level[next_level.len() - 1].clone());
            }

            nodes = next_level;
        }

        self.root = Some(Box::new(nodes.remove(0)));

        println!("Merkle Tree built successfully.");
    }

    fn find_root(&self) -> Option<String> {
        self.root.as_ref().map(|r| r.hash.clone())
    }

    fn find_proof(&self, leaf_data: String) -> Vec<String> {
        let leaf_hash = hash(leaf_data);
        let idx = self
            .leaves
            .iter()
            .position(|x| *x == leaf_hash)
            .expect("Leaf not found");

        generate_proof(self.leaves.clone(), idx)
    }

    fn verify(&self, leaf_data: String, proof: Vec<String>) -> bool {
        let root = self.find_root().unwrap();
        verify_proof(root, leaf_data, proof, 0)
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
// STANDALONE FUNCTIONS
// ---------------------------------------------------

// calculating the merkle root
fn merkle_root(mut hs: Vec<String>) -> String {
    let mut n = hs.len();

    if n == 0 {
        return "".to_string();
    }

    while n > 1 {
        if n % 2 != 0 {
            hs.push(hs[n - 1].clone()); // duplicate last
        }

        let mut i = 0;
        while i < n {
            let left = &hs[i];
            let right = &hs[i + 1];
            let parent = hash(format!("{}{}", left, right));
            hs[i / 2] = parent;
            i += 2;
        }

        n = (n + 1) / 2;
    }

    hs[0].clone()
}

// generate merkle proof
fn generate_proof(mut hs: Vec<String>, mut idx: usize) -> Vec<String> {
    let mut n = hs.len();
    let mut proof = vec![];

    while n > 1 {
        let k = if idx % 2 == 0 {
            if idx + 1 < n { idx + 1 } else { idx }
        } else {
            idx - 1
        };

        proof.push(hs[k].clone());

        if n % 2 != 0 {
            hs.push(hs[n - 1].clone());
        }

        let mut next = vec![];
        let mut i = 0;

        while i < n {
            let parent = hash(format!("{}{}", hs[i], hs[min(i + 1, n - 1)]));
            next.push(parent);
            i += 2;
        }

        hs = next;
        idx /= 2;
        n = hs.len();
    }

    proof
}

// verify merkle proof
fn verify_proof(root: String, leaf: String, proof: Vec<String>, mut idx: usize) -> bool {
    let mut h = hash(leaf);

    for p in proof {
        let (left, right) = if idx % 2 == 0 {
            (h.clone(), p)
        } else {
            (p, h.clone())
        };

        h = hash(format!("{}{}", left, right));
        idx /= 2;
    }

    h == root
}

// ---------------------------------------------------
// MAIN
// ---------------------------------------------------

fn main() {
    let data = vec![
        "A".to_string(),
        "B".to_string(),
        "C".to_string(),
        "D".to_string(),
    ];

    let mut tree = MerkleTree::new();
    tree.build(data.clone());

    println!("Root: {:?}", tree.find_root());

    let proof = tree.find_proof("A".to_string());
    println!("Proof for A: {:?}", proof);

    let ok = verify_proof(tree.find_root().unwrap(), "A".to_string(), proof, 0);
    println!("Verification: {}", ok);

    // standalone root calc
    let leaf_hashes: Vec<String> = data.iter().map(|x| hash(x)).collect();
    println!("Standalone merkle root: {}", merkle_root(leaf_hashes));
}
