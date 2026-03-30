#![no_std]
use soroban_sdk::{
    contract, contractevent, contractimpl, contracttype, symbol_short, Address, Env, Map, String,
    Symbol,
};

/// NFT metadata stored on-chain
#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub struct NFTMetadata {
    pub name: String,
    pub description: String,
    pub uri: String,
}

/// Event emitted when an NFT is minted
#[contractevent(data_format = "single-value")]
pub struct Mint {
    #[topic]
    to: Address,
    token_id: u64,
}

/// Event emitted when an NFT is transferred
#[contractevent(data_format = "single-value")]
pub struct Transfer {
    #[topic]
    from: Address,
    #[topic]
    to: Address,
    token_id: u64,
}

/// Event emitted when an NFT is burned
#[contractevent(data_format = "single-value")]
pub struct Burn {
    #[topic]
    from: Address,
    token_id: u64,
}

const ADMIN: Symbol = symbol_short!("ADMIN");
const TOKEN_COUNT: Symbol = symbol_short!("COUNT");
const NFT_META: Symbol = symbol_short!("NFT_META");
const OWNER: Symbol = symbol_short!("OWNER");

#[contract]
pub struct NFTContract;

#[contractimpl]
impl NFTContract {
    /// Initialize the NFT contract with admin address
    pub fn initialize(env: Env, admin: Address) {
        if env.storage().instance().has(&ADMIN) {
            panic!("Contract already initialized");
        }
        env.storage().instance().set(&ADMIN, &admin);
        env.storage().instance().set(&TOKEN_COUNT, &0_u64);
    }

    /// Mint a new NFT to a recipient
    pub fn mint(env: Env, to: Address, name: String, description: String, uri: String) -> u64 {
        let admin: Address = env
            .storage()
            .instance()
            .get(&ADMIN)
            .expect("Contract not initialized");
        admin.require_auth();

        let token_id: u64 = env.storage().instance().get(&TOKEN_COUNT).unwrap_or(0_u64);
        let new_token_id = token_id + 1;

        // Store NFT metadata
        let metadata = NFTMetadata {
            name,
            description,
            uri,
        };
        env.storage()
            .instance()
            .set(&(NFT_META, new_token_id), &metadata);

        // Store owner
        env.storage().instance().set(&(OWNER, new_token_id), &to);

        // Increment token counter
        env.storage().instance().set(&TOKEN_COUNT, &new_token_id);

        // Emit mint event
        Mint {
            to: to.clone(),
            token_id: new_token_id,
        }
        .publish(&env);

        new_token_id
    }

    /// Transfer NFT to another address
    pub fn transfer(env: Env, from: Address, to: Address, token_id: u64) {
        from.require_auth();

        let owner: Address = env
            .storage()
            .instance()
            .get(&(OWNER, token_id))
            .expect("Token does not exist");

        if owner != from {
            panic!("Not the owner");
        }

        env.storage().instance().set(&(OWNER, token_id), &to);

        // Emit transfer event
        Transfer {
            from: from.clone(),
            to: to.clone(),
            token_id,
        }
        .publish(&env);
    }

    /// Get the owner of an NFT
    pub fn owner_of(env: Env, token_id: u64) -> Address {
        env.storage()
            .instance()
            .get(&(OWNER, token_id))
            .expect("Token does not exist")
    }

    /// Get NFT metadata
    pub fn get_metadata(env: Env, token_id: u64) -> NFTMetadata {
        env.storage()
            .instance()
            .get(&(NFT_META, token_id))
            .expect("Token does not exist")
    }

    /// Get total supply of NFTs
    pub fn total_supply(env: Env) -> u64 {
        env.storage().instance().get(&TOKEN_COUNT).unwrap_or(0_u64)
    }

    /// Get all NFTs owned by an address
    pub fn tokens_of_owner(env: Env, owner: Address) -> Map<u64, NFTMetadata> {
        let total: u64 = env.storage().instance().get(&TOKEN_COUNT).unwrap_or(0_u64);
        let mut result = Map::new(&env);

        for token_id in 1..=total {
            if let Some(token_owner) = env
                .storage()
                .instance()
                .get::<(Symbol, u64), Address>(&(OWNER, token_id))
            {
                if token_owner == owner {
                    if let Some(metadata) = env
                        .storage()
                        .instance()
                        .get::<(Symbol, u64), NFTMetadata>(&(NFT_META, token_id))
                    {
                        result.set(token_id, metadata);
                    }
                }
            }
        }

        result
    }

    /// Burn an NFT (only owner can burn)
    pub fn burn(env: Env, from: Address, token_id: u64) {
        from.require_auth();

        let owner: Address = env
            .storage()
            .instance()
            .get(&(OWNER, token_id))
            .expect("Token does not exist");

        if owner != from {
            panic!("Not the owner");
        }

        // Remove metadata and owner
        env.storage().instance().remove(&(NFT_META, token_id));
        env.storage().instance().remove(&(OWNER, token_id));

        // Emit burn event
        Burn {
            from: from.clone(),
            token_id,
        }
        .publish(&env);
    }
}

mod test;
