// Chain.rs wraps a Vec<Block>, enforces genesis and sequential linking invariants on append
// and verifies an entire chain from first principles

// Bring `Block` into scope from the sibling `block` module so `Blockchain` can
// own, append, and audit blocks without duplicating hashing logic
use crate::block::Block;

// `Serialize` is derived here so an entire chain snapshot can later be exported
// for diagnostics, fixtures, or P2P sync responses.
use serde::Serialize;

// `fmt` provides `Display` and `Debug` formatting traits for structured, 
// human-readable validation errors
use std::fmt;

/// Typed error variants retruned when constructing, appending to, or auditing
/// a `Blockchain` 
/// Uses enum instead of raw strings to let callers and tests
/// match on exact failure modes
#[derive(Debug, PartialEq, Eq)]
pub enum ChainError{
    // Returned when an operation expects at least a genesis block (height 0)
    // but receives an empty chain
    EmptyChain,
    
    // Returned when the first block does not have `index == 0`or its 
    // `prev_hash` does not match the expected genesis anchor
    InvalidGenesis{expected_prev_hash: String, actual_prev_hash: String},

    // Returned when `blcok.index` is not strictly `previous.index + 1` 
    // eliminating gaps, duplicates, or out-of-order heights
    NonSequentialIndex{expected: u64, actual: u64},

    // Returned when `block.prev_hash` does not equal `previous.hash`, breaking 
    // the cryptographic back-pointer invariant.
    BrokenPrevHash{index: u64, expected: String, actual: String},

    // Returned when a block's stored `hash` disagrees with `compute_hash()`
    // meaning its fields or cached digest were tampered with or corrupted.
    HashMismatch{index: u64, stored: String, computed: String},
}

// Implements `Display` so `ChainError` can be printed cleanly in logs, CLI
// output and test assertions
impl fmt::Display for ChainError{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result{
        match self{
            ChainError::EmptyChain => write!(f, "blockchain contains no blocks"),
            ChainError::InvalidGenesis{
                expected_prev_hash,
                actual_prev_hash,
            } => write!(
                f, 
                "invalid genesis prev_hash: expected {expected_prev_hash}, got {actual_prev_hash}"
            ),
            ChainError::NonSequentialIndex{expected, actual} => write!(
                f, 
                "non-sequential block index: expected {expected}, got {actual}"
            ),
            ChainError::BrokenPrevHash{
                index, 
                expected,
                actual,
            } => write!(
                f,
                "broken prev_hash at block {index}: expected {expected}, got {actual}"
            ),
            ChainError::HashMismatch{
                index,
                stored,
                computed,
            } => write!(
                f,
                "hash mismatch at block {index}: stored {stored}, computed {computed}"
            ),
        }
    }
}

// Implements `std::error::Error` so `ChainError` integrates with `?`, `anyhow`,
// and standard Rust error-handling ecosystems.
impl std::error::Error for ChainError {}

/// In-memory ledger container holding an ordered sequence of blocks and the
/// sentinel `prev_hash` expected by the genesis block
#[derive(Debug, Clone, Serialize)]
pub struct Blockchain{
    // ordered blocks form height 0 (genesis) up to current tip
    pub blocks: Vec<Block>,

    // Expected `prev_hash` value for block 0 (e.g., 64 `'0'` characters)
    // storing this makes genesis validation explicit and configuraable
    pub genesis_prev_hash: String,
}

impl Blockchain{
    /// Initializes a new `Blockchain` containig only a valid genesis block
    pub fn new(genesis: Block, genesis_prev_hash: String) -> Result<Self, ChainError>{
        // Confirms the genesis block's own digest matches its fields before
        //accepting it as the root of trust
        let computed = genesis.compute_hash();
        if genesis.hash != computed {
            return Err(ChainError::HashMismatch{
                index: genesis.index,
                stored: genesis.hash,
                computed,
            });
        }

        // Enforces position of genesis at height 0 so height math stays invariant
        if genesis.index != 0{
            return Err(ChainError::NonSequentialIndex{
                expected: 0,
                actual: genesis.index,
            });
        }

        // Enforces that genesis points to the configured sentinel anchor
        if genesis.prev_hash != genesis_prev_hash{
            return Err(ChainError::InvalidGenesis{
                expected_prev_hash: genesis_prev_hash,
                actual_prev_hash: genesis.prev_hash,
            });
        }

        // Constructs the chain with the genesis block as the initial tip
        Ok(Self{
            blocks: vec![genesis],
            genesis_prev_hash,
        })
    }

    /// Returns a reference to the lates block in the chain, if non-empty
    pub fn tip(&self) -> Option<&Block>{
        // `last()` avoids panicking on an empty `Vec` (vector) and runs in 0(1)
        self.blocks.last()
    }

    /// Appends a candidate block after verifying its self-hash, index sequence,
    /// and `prev_hash` link to the current tip
    pub fn append_block(&mut self, block: Block) -> Result<(), ChainError>{
        // A guard against an uninitialized chain before indexing `self.blocks`
        let prev = self.tip().ok_or(ChainError::EmptyChain)?;

        // Recompute the candidate block's digest from its fields to reject
        // forged or altered cached hashes before mutating state
        let computed = block.compute_hash();
        if block.hash != computed {
            return Err(ChainError::HashMismatch{
                index: block.index,
                stored: block.hash,
                computed,
            });
        }

        // Require strictly consecutive heights (`prev.index + 1`) 
        let expected_index = prev.index + 1;
        if block.index != expected_index{
            return Err(ChainError::NonSequentialIndex{
                expected: expected_index,
                actual: block.index,
            });
        }

        // Requires cryptographic linkage to the predecessor's digest
        if block.prev_hash != prev.hash{
            return Err(ChainError::BrokenPrevHash{
                index: block.index,
                expected: prev.hash.clone(),
                actual: block.prev_hash,
            });
        }

        // Commits the block to the ledger if all invariants pass
        self.blocks.push(block);
        Ok(())
    }

    /// Audits the entire chain from genesis to tip, returning `Ok(())` only if 
    /// every block is self-consistent, sequentially indexed, and linked.
    pub fn validate(&self) -> Result<(), ChainError>{
        // Fetches genesis first; Empty slices will not represent a valid chain
        let genesis = self.blocks.first().ok_or(ChainError::EmptyChain)?;

        // checks genesis's height invariant
        if genesis.index != 0{
            return Err(ChainError::NonSequentialIndex{
                expected: 0,
                actual: genesis.index,
            });
        }

        // checks genesis sentinel anchor
        if genesis.prev_hash != self.genesis_prev_hash{
            return Err(ChainError::InvalidGenesis{
                expected_prev_hash: self.genesis_prev_hash.clone(),
                actual_prev_hash: genesis.prev_hash.clone(),
            });
        }

        // checks genesis's recomputed SHA-256 digest
        let genesis_computed = genesis.compute_hash();
        if genesis.hash != genesis_computed{
            return Err(ChainError::HashMismatch{
                index: genesis.index,
                stored: genesis.hash.clone(),
                computed: genesis_computed,
            });
        }

        // Walks every adjacent pair `(prev, curr)` using `windows(2)` to
        // verify both intra-block integrity and inter-block chaining in one pass
        for pair in self.blocks.windows(2){
            let prev = &pair[0];
            let curr = &pair[1];

            // Verifies `curr` was not mutated after its hash was cached
            let curr_computed = curr.compute_hash();
            if curr.hash != curr_computed{
                return Err(ChainError::HashMismatch{
                    index: curr.index,
                    stored: curr.hash.clone(),
                    computed: curr_computed,
                });
            }

            // Verifies contiguous block numbering
            let expected_index = prev.index + 1;
            if curr.index != expected_index{
                return Err(ChainError::NonSequentialIndex{
                    expected: expected_index,
                    actual: curr.index,
                });
            }

            // Verifies `curr.prev_hash` still matches `prev.hash`
            // if someone modifies `prev.data` and recomputes `prev.hash`
            // this check catches the cascading break on `curr`
            if curr.prev_hash != prev.hash{
                return Err(ChainError::BrokenPrevHash{
                    index: curr.index,
                    expected: prev.hash.clone(),
                    actual: curr.prev_hash.clone(),
                });
            }
        }

        Ok(())
    }
}