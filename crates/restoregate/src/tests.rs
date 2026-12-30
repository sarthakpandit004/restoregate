use crate::{advance_ledger, assert_restore_gate, scan, set_testnet_ttl_defaults};
use soroban_sdk::{
    testutils::{storage::Persistent as _, Address as _, Ledger as _},
    Address, Env,
};
use vault_buggy::{DataKey, VaultBuggy, VaultBuggyClient};
use vault_fixed::{VaultFixed, VaultFixedClient};

fn setup_buggy() -> (Env, Address, Address, VaultBuggyClient<'static>) {
    let env = Env::default();
    set_testnet_ttl_defaults(&env);
    env.ledger().with_mut(|info| info.sequence_number = 1_000_000);
    env.mock_all_auths();
    let contract_id = env.register(VaultBuggy, ());
    let client = VaultBuggyClient::new(&env, &contract_id);
    let user = Address::generate(&env);
    (env, contract_id, user, client)
}

#[test]
fn naive_withdraw_passes_after_persistent_expiry() {
    let (env, contract_id, user, client) = setup_buggy();
    assert_eq!(client.deposit(&user, &1_000), 1_000);
    env.as_contract(&contract_id, || {
        env.storage().instance().extend_ttl(200_000, 250_000);
    });

    let ttl = env.as_contract(&contract_id, || {
        env.storage()
            .persistent()
            .get_ttl(&DataKey::Shares(user.clone()))
    });
    advance_ledger(&env, ttl + 1);

    // This is the false pass: the test host restored the archived shares.
    assert_eq!(client.withdraw(&user, &400), 600);
    assert_eq!(client.shares(&user), 600);
}

#[test]
fn restoregate_fails_before_the_silent_restore() {
    let (env, contract_id, user, client) = setup_buggy();
    client.deposit(&user, &1_000);
    env.as_contract(&contract_id, || {
        env.storage().instance().extend_ttl(200_000, 250_000);
    });

    let ttl = env.as_contract(&contract_id, || {
        env.storage()
            .persistent()
            .get_ttl(&DataKey::Shares(user.clone()))
    });
    advance_ledger(&env, ttl + 1);

    let err = assert_restore_gate(&env).expect_err("archived shares must fail the gate");
    assert!(
        !err.archived_persistent_or_instance.is_empty(),
        "scan should list the archived share entry"
    );
}

#[test]
fn get_ttl_after_expiry_hides_the_archive() {
    let (env, contract_id, user, client) = setup_buggy();
    client.deposit(&user, &1_000);
    env.as_contract(&contract_id, || {
        env.storage().instance().extend_ttl(200_000, 250_000);
    });
    let ttl = env.as_contract(&contract_id, || {
        env.storage()
            .persistent()
            .get_ttl(&DataKey::Shares(user.clone()))
    });
    advance_ledger(&env, ttl + 1);

    let before = scan(&env);
    assert!(!before.archived_persistent_or_instance.is_empty());

    // Official docs: get_ttl on an expired persistent entry restores it.
    let restored_ttl = env.as_contract(&contract_id, || {
        env.storage()
            .persistent()
            .get_ttl(&DataKey::Shares(user.clone()))
    });
    assert!(restored_ttl > 0);

    let after = scan(&env);
    assert!(
        after.archived_persistent_or_instance.is_empty(),
        "get_ttl restored the entry, so a later scan no longer sees the archive"
    );
}

#[test]
fn fixed_vault_survives_the_same_ledger_jump() {
    let env = Env::default();
    set_testnet_ttl_defaults(&env);
    env.ledger().with_mut(|info| {
        info.sequence_number = 1_000_000;
        info.max_entry_ttl = 3_110_400;
    });
    env.mock_all_auths();
    let contract_id = env.register(VaultFixed, ());
    let client = VaultFixedClient::new(&env, &contract_id);
    let user = Address::generate(&env);

    assert_eq!(client.deposit(&user, &1_000), 1_000);
    advance_ledger(&env, 120_960);
    assert_restore_gate(&env).expect("fixed vault should still be live");
    assert_eq!(client.withdraw(&user, &400), 600);
}
