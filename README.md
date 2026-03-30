# Stellar NFT Minting DApp

**Stellar NFT Minting DApp** — NFT minting and management on blockchain (Stellar Soroban)

## Description

This application is a decentralized smart contract on the Stellar network using Soroban SDK. Users can mint, transfer, and manage NFTs (Non-Fungible Tokens) directly on-chain. Each NFT has unique metadata including name, description, and URI, stored transparently and managed only through contract functions, without depending on centralized databases.

Each NFT has a unique token ID and is stored in the contract's instance storage.

## Vision

- **Decentralization**: NFTs are not locked in a single application server
- **Ownership**: Control over data follows the account that interacts with the contract
- **Verifiable trail**: Minting, transfer, and burning of NFTs can be audited on the explorer
- **Low cost & fast**: Leveraging the characteristics of the Stellar network

## Key Features

1. **Initialize contract** — `initialize(admin)` - Set up contract with admin address
2. **Mint NFT** — `mint(to, name, description, uri)` - Create a new unique NFT
3. **Transfer NFT** — `transfer(from, to, token_id)` - Transfer ownership of an NFT
4. **Get owner** — `owner_of(token_id)` - Query who owns a specific NFT
5. **Get metadata** — `get_metadata(token_id)` - Retrieve NFT metadata
6. **Get total supply** — `total_supply()` - Get the total number of NFTs minted
7. **Get user NFTs** — `tokens_of_owner(owner)` - Get all NFTs owned by an address
8. **Burn NFT** — `burn(from, token_id)` - Destroy an NFT (only owner can burn)

## Technical Details

- **Language**: Rust (Soroban SDK 25)
- **Crate**: `contracts/recipes` (package name: `nft-minting`)
- **NFT Standard**: Following Stellar token interface principles for interoperability

## NFT Structure

Each NFT contains:
- **Token ID**: Unique identifier (u64)
- **Owner**: Address that owns the NFT
- **Metadata**:
  - **Name**: NFT name
  - **Description**: NFT description
  - **URI**: Link to external metadata/image (e.g., IPFS, HTTP)

## Getting Started

```bash
# Run tests
cargo test -p nft-minting

# Build the contract
cargo build -p nft-minting --target wasm32v1-none --release
```

## Contract Functions

| Function | Description |
|----------|-------------|
| `initialize` | Initialize contract with admin address |
| `mint` | Create a new NFT with metadata (admin only) |
| `transfer` | Transfer NFT ownership from one address to another |
| `owner_of` | Query the owner of a specific token ID |
| `get_metadata` | Get the metadata for a specific token ID |
| `total_supply` | Get total number of NFTs minted |
| `tokens_of_owner` | Get all NFTs owned by a specific address |
| `burn` | Burn/destroy an NFT (owner only) |

## Usage Example

```rust
// Initialize the contract
contract.initialize(&admin);

// Mint an NFT
let token_id = contract.mint(
    &recipient,
    &String::from_str(&env, "Stellar Punk #1"),
    &String::from_str(&env, "A unique digital collectible"),
    &String::from_str(&env, "ipfs://QmXx...")
);

// Transfer NFT
contract.transfer(&from_address, &to_address, &token_id);

// Query owner
let owner = contract.owner_of(&token_id);

// Get all NFTs owned by an address
let nfts = contract.tokens_of_owner(&owner);
```

## Deployment

To deploy to testnet:

```bash
stellar contract build
stellar contract deploy \
    --wasm target/wasm32v1-none/release/nft_minting.wasm \
    --source-account <your-account> \
    --network testnet
```

## Smart Contract Implementation

The NFT contract implements core NFT functionality:
- **Unique tokens**: Each NFT has a unique token ID
- **Metadata storage**: Name, description, and URI stored on-chain
- **Ownership tracking**: Each token has a single owner
- **Transfer mechanism**: Owners can transfer their NFTs
- **Burn capability**: Owners can permanently destroy their NFTs
- **Query functions**: Check ownership, metadata, and total supply

## References

- [Stellar Documentation](https://developers.stellar.org/docs)
- [Soroban Token Interface](https://developers.stellar.org/docs/tokens/token-interface)
- [Soroban Examples](https://github.com/stellar/soroban-examples)

---

**Stellar NFT Minting DApp** — Mint and manage NFTs on Stellar blockchain
