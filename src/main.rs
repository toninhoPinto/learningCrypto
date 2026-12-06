use chrono::Utc;
use libp2p::multihash::Code::Sha2_256;
use log::{info, warn};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub struct App {
    pub blocks: Vec<Block>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Block {
    pub id: u64,
    pub hash: String,
    pub previous_hash: String,
    pub timestamp: i64,
    pub data: String,
    pub nonce: u64,
}

impl Block {
    fn new(id: u64, previous_hash: String, data: String) -> Block {
        let n = Utc::now();
        let (nonce, hash) = mine_block(id, n.timestamp(), &previous_hash, &data);
        return Block {
            id: id,
            hash: hash,
            previous_hash: previous_hash,
            timestamp: n.timestamp(),
            data: data,
            nonce: nonce,
        };
    }
}

fn mine_block(id: u64, timestamp: i64, hash: &str, data: &str) -> (u64, String) {
    info!("mining block...");
    let mut nonce = 0;

    loop {
        let hash = calculate_hash(id, timestamp, hash, data, nonce);
        let binary_hash = hash_to_binary_representation(&hash);
        if binary_hash.starts_with(DIFFICULTY_PREFIX) {
            info!(
                "mined! nonce: {}, hash: {}, binary hash: {}",
                nonce,
                hex::encode(&hash),
                binary_hash
            );
            return (nonce, hex::encode(hash));
        }

        nonce += 1;
    }
}

fn calculate_hash(id: u64, timestamp: i64, data: &str, prev_hash: &str, nonce: u64) -> Vec<u8> {
    let data = serde_json::json!({
        "id": id,
        "timestamp": timestamp,
        "previous_hash": prev_hash,
        "data": data,
        "nonce": nonce,
    });

    let mut hasher = Sha256::new();
    hasher.update(data.to_string().as_bytes());
    return hasher.finalize().to_vec().to_owned();
}

const DIFFICULTY_PREFIX: &str = "00";

fn to_binary_representation(hash: String) -> String {
    return hash_to_binary_representation(&hex::decode(hash).expect("can decode from hex"));
}

fn hash_to_binary_representation(hash: &[u8]) -> String {
    let mut res: String = String::new();
    for c in hash {
        res.push_str(&format!("{:b}", c));
    }
    res
}

impl App {
    fn new() -> App {
        Self { blocks: vec![] }
    }

    fn genesis(&mut self) {
        let genesis_block = Block {
            id: 0,
            timestamp: Utc::now().timestamp(),
            previous_hash: String::from("genesis"),
            data: String::from("genesis!"),
            nonce: 2836,
            hash: "0000f816a87f806bb0073dcf026a64fb40c946b5abee2573702828694d5b4c43".to_string(),
        };
        self.blocks.push(genesis_block);
    }

    fn choose_chain(&mut self, local: Vec<Block>, remote: Vec<Block>) -> Vec<Block> {
        let is_local_valid = self.is_chain_valid(&local);
        let is_remote_valid = self.is_chain_valid(&remote);

        if is_remote_valid && is_remote_valid {
            if local.len() > remote.len() {
                local
            } else {
                remote
            }
        } else if is_local_valid {
            local
        } else if is_remote_valid {
            remote
        } else {
            panic!("local and remote chains are both invalid");
        }
    }

    fn is_chain_valid(&self, chain: &[Block]) -> bool {
        //skip genesis block
        for i in 1..chain.len() {
            let first = chain.get(i - 1).expect("has to exist");
            let second = chain.get(i).expect("has to exist");
            if !self.is_block_valid(second, first) {
                return false;
            }
        }
        return true;
    }

    fn is_block_valid(&self, b: &Block, prev_b: &Block) -> bool {
        if b.previous_hash != prev_b.hash {
            warn!("block with id: {} has wrong previous hash", b.id);
            return false;
        } else if !to_binary_representation(b.hash).starts_with(DIFFICULTY_PREFIX) {
            warn!("block with id: {} has invalid difficulty", b.id);
            return false;
        } else if b.id != prev_b.id + 1 {
            warn!(
                "block with id: {} is not the next block after the latest: {}",
                b.id, prev_b.id
            );
            return false;
        } else if hex::encode(calculate_hash(
            b.id,
            b.timestamp,
            &b.previous_hash,
            &b.data,
            b.nonce,
        )) != b.hash
        {
            warn!("block with id: {} has invalid hash", b.id);
            return false;
        }
        return true;
    }
}

fn main() {
    println!("Hello, world!");
}
