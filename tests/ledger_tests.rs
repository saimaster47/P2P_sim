// Integration test exercise public module APIs (e.g., block and chain) 
// similar to the way external consumers would 

// Import binary crate modlues via relative path 
// binary crates (`src/main.rs`) do not automatically expose
// a `lib` target unless `src/lib.rs` exists 

#[path = "../src/block.rs"]
mod block;

#[path = "../src/chain.rs"]
mod chain;

use block::Block;
use chain::{Blockchain, ChainError};

// Helper to build a valid two-block chain for reuse across test cases
fn sample_chain() -> Blockchain{
    let genesis_prev = "0".repeat(64);
    let genesis = Block::new(
        0,
        1_735_689_600,
        String::from("genesis"),
        genesis_prev.clone(),
        0,
    );
    let mut chain = Blockchain::new(genesis.clone(), genesis_prev).unwrap();

    let block_1 = Block::new(1, 1_735_689_660, String::from("tx1"), genesis.hash, 0);
    chain.append_block(block_1).unwrap();
    chain
}

#[test]
fn genesis_linking_and_validation_succeed(){
    // builds a valid chain with genesis + block 1
    let chain = sample_chain();

    // Confirms the back-pointer invariant holds on block 1
    assert_eq!(chain.blocks[1].prev_hash, chain.blocks[0].hash);

    // Confirms full-chain audit returns `Ok(())`
    assert_eq!(chain.validate(), Ok(()));

}

#[test]
fn tampering_block_data_triggers_hash_mismatch(){
    // Starts from a valid chain
    let mut chain = sample_chain();

    // Mutates `data` on block 1 without recomputing `hash` (simulating
    // memory corruption or payload tampering)
    chain.blocks[1].data = String::from("tx1: tampered amount");

    // Validation must detect that `stored != computed` at index 1
    let err = chain.validate().unwrap_err();
    assert!(matches!(err, ChainError::HashMismatch{index: 1, ..}));

}

#[test]
fn recomputing_tampered_block_breaks_next_prev_hash(){
    // Starts from a valid chain and appends a third block
    let mut chain = sample_chain();
    let block_2 = Block::new(
        2,
        1_735_689_720,
        String::from("tx2"),
        chain.tip().unwrap().hash.clone(),
        0,
    );
    chain.append_block(block_2).unwrap();

    // Attacker modifies block 1 and recomputes its cached `hash` so block 1
    // looks internally consistent.
    chain.blocks[1].data = String::from("tx1: forged");
    chain.blocks[1].hash = chain.blocks[1].compute_hash();

    // Intra-block hash check on block 1 now passes so validation MUST catch
    // the broken `prev_hash` link on block 2
    let err = chain.validate().unwrap_err();
    assert!(matches!(err, ChainError::BrokenPrevHash{index: 2, ..}));

}

#[test]
fn append_rejects_wrong_prev_hash(){
    // Starts from a valid chain
    let mut chain = sample_chain();

    // Crafts a block 2 pointing to a fake predecessor hash
    let bad_block = Block::new(
        2,
        1_735_689_720,
        String::from("tx2"),
        String::from("f".repeat(64)),
        0,
    );

    // `append_block` rejects cought hash before mutating `chain.blocks`
    let err = chain.append_block(bad_block).unwrap_err();
    assert!(matches!(err, ChainError::BrokenPrevHash{index: 2, ..}));
    assert_eq!(chain.blocks.len(), 2);
}

#[test]
fn block_and_chain_serialize_to_json_with_expected_fields(){
    // builds a valid chain and serializes it to JSON via `serde_json`
    let chain = sample_chain();
    let json = serde_json::to_string(&chain).expect("chain should serialize");

    // Parses back into a generic JSON vale to assert key presence and 
    // values without coupling to whitespace formatting
    let parsed: serde_json::Value = serde_json::from_str(&json).expect("valid JSON");


    // Confirms top-level fields and block payload fields survived serialization
    assert_eq!(parsed["genesis_prev_hash"], "0".repeat(64));
    assert_eq!(parsed["blocks"][0]["index"], 0);
    assert_eq!(parsed["blocks"][1]["prev_hash"], chain.blocks[0].hash);
    assert_eq!(parsed["blocks"][1]["hash"], chain.blocks[1].hash);
}