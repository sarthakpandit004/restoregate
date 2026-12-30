#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env};

/// Persistent share record. The buggy vault never extends this entry's TTL.
#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Shares(Address),
}

#[contract]
pub struct VaultBuggy;

#[contractimpl]
impl VaultBuggy {
    pub fn deposit(env: Env, user: Address, amount: i128) -> i128 {
        user.require_auth();
        if amount <= 0 {
            panic!("amount must be positive");
        }
        let key = DataKey::Shares(user);
        let current: i128 = env.storage().persistent().get(&key).unwrap_or(0);
        let next = current.checked_add(amount).expect("overflow");
        env.storage().persistent().set(&key, &next);
        next
    }

    pub fn withdraw(env: Env, user: Address, amount: i128) -> i128 {
        user.require_auth();
        if amount <= 0 {
            panic!("amount must be positive");
        }
        let key = DataKey::Shares(user);
        let current: i128 = env.storage().persistent().get(&key).unwrap_or(0);
        if current < amount {
            panic!("insufficient shares");
        }
        let next = current - amount;
        if next == 0 {
            env.storage().persistent().remove(&key);
        } else {
            env.storage().persistent().set(&key, &next);
        }
        next
    }

    pub fn shares(env: Env, user: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::Shares(user))
            .unwrap_or(0)
    }
}

mod test;
