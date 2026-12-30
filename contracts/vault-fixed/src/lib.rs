#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env};

/// Same vault as `vault-buggy`, except every write extends TTL on the share
/// record, the contract instance, and the contract code.
#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Shares(Address),
}

const DAY_IN_LEDGERS: u32 = 17_280;
const BUMP_THRESHOLD: u32 = 30 * DAY_IN_LEDGERS;
const BUMP_TO: u32 = 120 * DAY_IN_LEDGERS;

fn bump_instance_and_code(env: &Env) {
    env.storage()
        .instance()
        .extend_ttl(BUMP_THRESHOLD, BUMP_TO);
    env.deployer().extend_ttl_for_code(
        env.current_contract_address(),
        BUMP_THRESHOLD,
        BUMP_TO,
    );
}

#[contract]
pub struct VaultFixed;

#[contractimpl]
impl VaultFixed {
    pub fn deposit(env: Env, user: Address, amount: i128) -> i128 {
        user.require_auth();
        if amount <= 0 {
            panic!("amount must be positive");
        }
        bump_instance_and_code(&env);
        let key = DataKey::Shares(user);
        let current: i128 = env.storage().persistent().get(&key).unwrap_or(0);
        let next = current.checked_add(amount).expect("overflow");
        env.storage().persistent().set(&key, &next);
        env.storage()
            .persistent()
            .extend_ttl(&key, BUMP_THRESHOLD, BUMP_TO);
        next
    }

    pub fn withdraw(env: Env, user: Address, amount: i128) -> i128 {
        user.require_auth();
        if amount <= 0 {
            panic!("amount must be positive");
        }
        bump_instance_and_code(&env);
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
            env.storage()
                .persistent()
                .extend_ttl(&key, BUMP_THRESHOLD, BUMP_TO);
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
