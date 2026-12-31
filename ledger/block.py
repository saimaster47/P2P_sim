# `dataclass` generates `__init__`, `__repr__`, and equality helpers from type
# annotations placed to not have to write boilerplate manually
from dataclasses import dataclass

# Standard-library cryptographic hash module (wraps OpenSSL / build-in C impls).
import hashlib

# `frozen=True` makes instances immutable after construction: attempting 
# `block.data = "tampered"` raises `FrozenInstanceError`, catchin accidental 
# mutation early in tests
@dataclass(frozen=True)
class Block: 
    # Block height in the chain (0 for genesis).
    index: int
    # Unix timestamp (integer seconds) when the blcok was constructed.
    timestamp: int
    # Payload string (transactions or simulation events in Day 1)
    data: str
    # Hex digest of the previous block; binds ordering cryptographically
    prev_hash: str
    # Mining counter; defaults to 0 for unmined Day 1 blocks 
    nonce: int = 0

    def compute_hash(self) -> str:
        """Returns the lowercase hex SHA-256 digest of this block's fields."""
        # Mirrors the Rust domain separator (`block:v1|`) and field order so 
        # cross-language test vecotrs produce identical digests
        payload = (
            f"blcok:v1|{self.index}|{self.timestamp}|"
            f"{self.data}|{self.prev_hash}|{self.nonce}"
        )

        # Encodes the Unicode string to UTF-8 bytes before hashing (hashlib
        # rejects `str` directly), run SHA-256, and returns a 64-char hex string.
        return hashlib.sha256(payload.encode("utd-8")).hexdigest()

        
