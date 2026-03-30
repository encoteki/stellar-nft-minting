#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env, String};

#[test]
fn test_initialize_and_mint() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let user = Address::generate(&env);

    let contract_id = env.register(NFTContract, ());
    let client = NFTContractClient::new(&env, &contract_id);

    // Initialize contract
    client.initialize(&admin);

    // Mint NFT
    let name = String::from_str(&env, "Stellar NFT #1");
    let description = String::from_str(&env, "First NFT on Stellar");
    let uri = String::from_str(&env, "https://example.com/nft/1");

    let token_id = client.mint(&user, &name, &description, &uri);
    assert_eq!(token_id, 1);

    // Check owner
    let owner = client.owner_of(&token_id);
    assert_eq!(owner, user);

    // Check metadata
    let metadata = client.get_metadata(&token_id);
    assert_eq!(metadata.name, name);
    assert_eq!(metadata.description, description);
    assert_eq!(metadata.uri, uri);

    // Check total supply
    assert_eq!(client.total_supply(), 1);
}

#[test]
fn test_mint_multiple_nfts() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let user1 = Address::generate(&env);
    let user2 = Address::generate(&env);

    let contract_id = env.register(NFTContract, ());
    let client = NFTContractClient::new(&env, &contract_id);

    client.initialize(&admin);

    // Mint first NFT
    let token_id1 = client.mint(
        &user1,
        &String::from_str(&env, "NFT #1"),
        &String::from_str(&env, "First NFT"),
        &String::from_str(&env, "https://example.com/1"),
    );

    // Mint second NFT
    let token_id2 = client.mint(
        &user2,
        &String::from_str(&env, "NFT #2"),
        &String::from_str(&env, "Second NFT"),
        &String::from_str(&env, "https://example.com/2"),
    );

    assert_eq!(token_id1, 1);
    assert_eq!(token_id2, 2);
    assert_eq!(client.total_supply(), 2);

    assert_eq!(client.owner_of(&token_id1), user1);
    assert_eq!(client.owner_of(&token_id2), user2);
}

#[test]
fn test_transfer() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let user1 = Address::generate(&env);
    let user2 = Address::generate(&env);

    let contract_id = env.register(NFTContract, ());
    let client = NFTContractClient::new(&env, &contract_id);

    client.initialize(&admin);

    let token_id = client.mint(
        &user1,
        &String::from_str(&env, "NFT #1"),
        &String::from_str(&env, "First NFT"),
        &String::from_str(&env, "https://example.com/1"),
    );

    // Transfer NFT from user1 to user2
    client.transfer(&user1, &user2, &token_id);

    // Check new owner
    assert_eq!(client.owner_of(&token_id), user2);
}

#[test]
fn test_burn() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let user = Address::generate(&env);

    let contract_id = env.register(NFTContract, ());
    let client = NFTContractClient::new(&env, &contract_id);

    client.initialize(&admin);

    let token_id = client.mint(
        &user,
        &String::from_str(&env, "NFT #1"),
        &String::from_str(&env, "First NFT"),
        &String::from_str(&env, "https://example.com/1"),
    );

    assert_eq!(client.total_supply(), 1);

    // Burn NFT
    client.burn(&user, &token_id);

    // Total supply remains same but NFT metadata is removed
    assert_eq!(client.total_supply(), 1);
}

#[test]
fn test_tokens_of_owner() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let user1 = Address::generate(&env);
    let user2 = Address::generate(&env);

    let contract_id = env.register(NFTContract, ());
    let client = NFTContractClient::new(&env, &contract_id);

    client.initialize(&admin);

    // Mint 3 NFTs - 2 for user1, 1 for user2
    client.mint(
        &user1,
        &String::from_str(&env, "NFT #1"),
        &String::from_str(&env, "First NFT"),
        &String::from_str(&env, "https://example.com/1"),
    );

    client.mint(
        &user2,
        &String::from_str(&env, "NFT #2"),
        &String::from_str(&env, "Second NFT"),
        &String::from_str(&env, "https://example.com/2"),
    );

    client.mint(
        &user1,
        &String::from_str(&env, "NFT #3"),
        &String::from_str(&env, "Third NFT"),
        &String::from_str(&env, "https://example.com/3"),
    );

    // Check user1's NFTs
    let user1_tokens = client.tokens_of_owner(&user1);
    assert_eq!(user1_tokens.len(), 2);

    // Check user2's NFTs
    let user2_tokens = client.tokens_of_owner(&user2);
    assert_eq!(user2_tokens.len(), 1);
}

#[test]
#[should_panic(expected = "Contract already initialized")]
fn test_double_initialize() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);

    let contract_id = env.register(NFTContract, ());
    let client = NFTContractClient::new(&env, &contract_id);

    client.initialize(&admin);
    client.initialize(&admin); // Should panic
}

#[test]
#[should_panic(expected = "Token does not exist")]
fn test_owner_of_nonexistent() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);

    let contract_id = env.register(NFTContract, ());
    let client = NFTContractClient::new(&env, &contract_id);

    client.initialize(&admin);
    client.owner_of(&999_u64); // Should panic
}
