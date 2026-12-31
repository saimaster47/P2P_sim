// `serde::Serialize` allows the struct to be serialized into structured formats
// (such as JSON or binary encodings) will be useful for P2P gossip, presistence,
// or debugging snapshots without rewriting the struct. 
use serde::Serialize;

// `Digest` provides the common trait interfaace (`new`, `update`, `finalize`) for 
// cryptographic hashers in RustCrypto; `Sha256` is concrete 256-algorithm
use sha2::{Digest, Sha256};

//Attribute macros attached to `Block`:
// - `Debug`: enables `{:?}` / `{:#?}` formatting for logs and test failures.
// - `Clone`: allows duplicating a `Block` explicitly via `.clone()` (e.g., when 
//      retruning a snapshot or passing data across threads/tasks)
// - `Serialize`: generates serialization glue code for `serde`
#[derive(Debug, Clone, Serialize)]
pub struct Block {
    // Monotonic height/position in the chain (0 is typically the genesis block)
    pub index: u64,
    // Creation time as a Unix epoch timestamp (seconds; signed to allow pre-epoch
    // or delta math if ever needed , UTC seconds are standard)
    pub timestamp: i64,
    // Arbitrary payload (Placeholder for transactions/state diffs before UTXO/account
    // execution is wired in)
    pub data: String, 
    // Hex-encoded SHA-256 digest of the immediately preceding block. This is the 
    // cryptographic pointer that turns a list into a tamper-evident chain.
    pub prev_hash: String, 
    // Trial counter mutated during Proof-of-Work mining to search for a hash
    // below the target threshold. 
    pub nonce: u64,
    // cached hex-encoded SHA-256 digest of this block's canonical fields.
    // stored on the struct for fast reads, while `compute_hash()` remains the 
    // source of truth for verification.
    pub hash: String,
}

impl Block{
    /// Computes the canonical SHa-256 digest for this block's contents.
    ///
    /// Note: `self.hash` is intentionally omitted from the preimage so the digest
    /// is not circular; verification compares `block.hash == block.compute_hash()`.
    pub fn compute_hash(&self) -> String{
        // initializes a frech, zeroed SHA-256 internal compression state
        let mut hasher = Sha256::new();

        // builds a determinisitic byte representation of every committed field.
        // the `block:v1\` prefix acts as a domain separator (versioned schema tag)
        // so future format changes or cross-protocol inputs can't silently collide.
        // `|` delimiters separate fields, In a real wire protocol we would 
        // prefer length-prefixed framing if `data` can contain arbitrary bytes.
        let payload = format!(
            "block:v1|{}|{}|{}|{}|{}|",
            self.index, self.timestamp, self.data, self.prev_hash, self.nonce
        );

        // Feeds the UTF-8 bytes of `payload` into the sponge/compression function.
        // Calling `update` is straming-safe and equivalentto hashing one buffer
        hasher.update(payload.as_bytes());

        //Finalizes padding + length blcok to produce `[u8; 32]`, then encodes each
        // byte as two lowercase hex characters (64-character string)
        hex::encode(hasher.finalize())
    }

    /// Constructs a new `Block` and immediately populates its `hash` field from 
    /// its canonical contents.
    pub fn new(
        index: u64,
        timestamp: i64,
        data: String,
        prev_hash: String,
        nonce: u64,
    ) -> Self{
        // Stages the struct with a temp empty `hash` so all committed fields
        // are in place before computing the digest.
        let mut block = Self{
            index,
            timestamp,
            data,
            prev_hash,
            nonce,
            hash: String::new(),
        };

        // Computes and stores the initial digest. (ONce PoW is added, mining will
        // update `nonce` and re-run `compute_hash()` until the targe is met.)
        block.hash = block.compute_hash();

        // returns ownership of the initalized block to the caller.
        block
    }
}