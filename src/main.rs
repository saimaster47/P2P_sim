// Declare the `block` module so `rustc` compiles `src/block.rs` as part of 
// the `P2P_sim` binary crate
mod block;

// Registers chain.rs into the binarycrate
mod chain;

// Pulls `Block` into scope from the sibling module so we can construct a
// genesis block and smoke-test hashing.
use block::Block;

// Brings `Blockchain` into scope for append and full-chain validation
use chain::Blockchain;

fn main(){
    // Defines the 64-zero hex sentinel representing "no previous block" at height 0
    let genesis_prev_hash = "0".repeat(64);


    // Constructs the genesis block (height 0) with a sentinel `prev_hash`.
    let genesis = Block::new(
        0, 
        1_735_689_600,
        String::from("genesis: P2P-sim initialized"),
        // modified to become a consensus-agreed anchor with its initial
        // SHA-256 digest populated
        genesis_prev_hash.clone(),
        0,
    );

    // Initializes the chain and unwraps in the smoke test
    // Real P2P nodes would match on `Result` to handle corrupted snapshots
    let mut chain = Blockchain::new(genesis.clone(), genesis_prev_hash)
        .expect("genesis block should be valid");

    // Constructs block 1 linked directly to `genesis.hash` to verify chaning.
    let block_1 = Block::new(
        1,
        1_735_689_660,
        String::from("tx: alice -> bob(10)"),
        genesis.hash.clone(),
        0,
    );

    // Appends block 1 and verifies the entire chain passes validation
    chain
        .append_block(block_1)
        .expect("block_1 should link cleanly to genesis");
    chain.validate().expect("chain should pass full validation");


    // Prints a concise deagnostic summary for verification
    println!("Chain height: {}", chain.blocks.len());
    println!("Tip hash: {}", chain.tip().unwrap().hash);
}