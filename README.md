# P2P_sim

A Rust-based peer-to-peer(P2P) blockchain simulator built from first principles, starting with **Cryptography, Data Structures & Core Ledger Engines**

## Current Build 
- Configured `.gitignore` to exclude `target/`, local secrets (`.env`, keys/certs), logs, and OS/IDE artifacts.
- Implemented `Block` in `src/block.rs` with domain-separated canonical SHA-256 hashing (`block:v1|...`), `prev_hash` chaining, and `serde::Serialize` support.
- Added smoke-test entry point in `src/main.rs` verifying genesis creation, `prev_hash` linkage, and hash recomputation.
- Passing `cargo-check`

## Project Structure
```text
P2P-sim/
|-- .gitignore
|-- Cargo.toml
|-- README.md
|__ src/
    |-- main.rs # Binary entry point and hash/chain smoke checks
    |-- block.rs # Block struct, canonical encoding, and SHA-256 digest logic
```

## Requirements
- **Rust toolchain**: `rustc` and `cargo` (Rust `1.88+` recommended for `sha2` `0.11.x`, or pin `sha2 = "0.10" on older toolchains).
- **Crates**: `sha2`, `hex`, and `serde` (with `features = ["derive"]).

## Quick Start
```text
**Bash**
# verify dependency resolution
cargo check

# Run smoke test
cargo run

# run unit tests
cargo test

# lint for common Rust/Clippy issues 
cargo clippy --all-targets
```

## Design Notes
- **Canonical Hashing**: `Block::compute_hash()` hashes a versioned, delimited payload (`blcok:v1|index|timestamp|data|prev_hash|nonce`) excluding the cached `hash` field so tampering with any field invalidates the digest.
- **Chaining**: Each subsequent block stores `prev_hash` equal to its predecessor's `hash`, creating an append-only tamper-evident link.


## References
- Bitcoin White Paper (`bitcoin.org/bitcoin.pdf`)
- Anders Brownworth - Blockchain Demo (`andersbrownworth.com/blockchain)

