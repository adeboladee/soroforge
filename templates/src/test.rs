#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env, String};

#[test]
fn test_initialize_and_mint() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, contract::BasicToken);
    let client = contract::BasicTokenClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let user = Address::generate(&env);

    client.initialize(
        &admin,
        &7,
        &String::from_str(&env, "Soroban Token"),
        &String::from_str(&env, "STOK"),
    );

    assert_eq!(client.decimals(), 7);
    assert_eq!(client.name(), String::from_str(&env, "Soroban Token"));
    assert_eq!(client.symbol(), String::from_str(&env, "STOK"));

    client.mint(&user, &1000);
    assert_eq!(client.balance(&user), 1000);
}