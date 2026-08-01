use soroban_sdk::{contract, contractimpl, Address, Env, String};

use crate::events::{emit_burn, emit_mint, emit_transfer};
use crate::storage::{
    bump_instance, get_admin, get_decimals, get_name, get_symbol, has_admin,
    read_balance, set_admin, set_metadata, write_balance,
};

#[contract]
pub struct BasicToken;

#[contractimpl]
impl BasicToken {
    pub fn initialize(env: Env, admin: Address, decimals: u32, name: String, symbol: String) {
        if has_admin(&env) {
            panic!("already initialized");
        }

        set_admin(&env, &admin);
        set_metadata(&env, decimals, &name, &symbol);
        bump_instance(&env);
    }

    pub fn decimals(env: Env) -> u32 {
        get_decimals(&env)
    }

    pub fn name(env: Env) -> String {
        get_name(&env)
    }

    pub fn symbol(env: Env) -> String {
        get_symbol(&env)
    }

    pub fn balance(env: Env, id: Address) -> i128 {
        read_balance(&env, id)
    }

    pub fn transfer(env: Env, from: Address, to: Address, amount: i128) {
        from.require_auth();

        if amount <= 0 {
            panic!("amount must be positive");
        }

        let mut from_balance = read_balance(&env, from.clone());
        if from_balance < amount {
            panic!("insufficient balance");
        }

        let mut to_balance = read_balance(&env, to.clone());

        from_balance -= amount;
        to_balance += amount;

        write_balance(&env, from.clone(), from_balance);
        write_balance(&env, to.clone(), to_balance);

        emit_transfer(&env, from, to, amount);
    }

    pub fn mint(env: Env, to: Address, amount: i128) {
        let admin = get_admin(&env);
        admin.require_auth();

        if amount <= 0 {
            panic!("amount must be positive");
        }

        let mut to_balance = read_balance(&env, to.clone());
        to_balance += amount;

        write_balance(&env, to.clone(), to_balance);

        emit_mint(&env, admin, to, amount);
    }

    pub fn burn(env: Env, from: Address, amount: i128) {
        from.require_auth();

        if amount <= 0 {
            panic!("amount must be positive");
        }

        let mut from_balance = read_balance(&env, from.clone());
        if from_balance < amount {
            panic!("insufficient balance to burn");
        }

        from_balance -= amount;
        write_balance(&env, from.clone(), from_balance);

        emit_burn(&env, from, amount);
    }
}