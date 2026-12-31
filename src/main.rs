// Declare the `block` module so `rustc` compiles `src/block.rs` as part of 
// the `P2P_sim` binary crate
mod block;

// Pulls `Block` into scope from the sibling module so we can construct a
// genesis block and smoke-test hashing.
use block::Block;

fn main(){
    // Constructs the genesis block (height 0) with a sentinel `prev_hash`.
    // Later this will become a consensus-agreed anchor
    let genesis = Block::new(
        0, 
        1_735_689_600,
        String::from("genesis: P2P-sim initialized"),
        String::from("0".repeat(64)),
        0,
    );

    // Constructs block 1 linked directly to `genesis.hash` to verify chaning.
    let block_1 = Block::new(
        1,
        1_735_689_660,
        String::from("tx: alice -> bob(10)"),
        genesis.hash.clone(),
        0,
    );

    // Recomputes the digest from fields and confrims it matches the cached hash.
    let genesis_valid = genesis.hash == genesis.compute_hash();
    let chain_linked = block_1.prev_hash == genesis.hash;

    // Prints a concise deagnostic summary for verification
    println!("genesis valid: {genesis_valid}, hash: {}", genesis.hash);
    println!("block_1 linked: {chain_linked}, prev_hash: {}", block_1.prev_hash);
}