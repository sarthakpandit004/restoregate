#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env};

#[test]
fn deposit_then_withdraw() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(VaultBuggy, ());
    let client = VaultBuggyClient::new(&env, &contract_id);
    let user = Address::generate(&env);

    assert_eq!(client.deposit(&user, &1_000), 1_000);
    assert_eq!(client.withdraw(&user, &250), 750);
    assert_eq!(client.shares(&user), 750);
}
