use crate::{
    advance_ledger, assert_restore_gate, assert_restore_gate_for, scan, scan_contract,
    set_testnet_ttl_defaults,
};
use soroban_sdk::{
    testutils::{
        storage::{Instance as _, Persistent as _, Temporary as _},
        Address as _, Ledger as _,
    },
    Address, Env,
};
use vault_buggy::{DataKey, VaultBuggy, VaultBuggyClient};
use vault_fixed::{VaultFixed, VaultFixedClient};

fn setup_buggy() -> (Env, Address, Address, VaultBuggyClient<'static>) {
    let env = Env::default();
    set_testnet_ttl_defaults(&env);
    env.ledger()
        .with_mut(|info| info.sequence_number = 1_000_000);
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

#[test]
fn scan_does_not_restore_an_archived_share_entry() {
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

    let first = scan_contract(&env, &contract_id);
    let second = scan_contract(&env, &contract_id);
    assert_eq!(first.archived_persistent_or_instance.len(), 1);
    assert_eq!(second.archived_persistent_or_instance.len(), 1);
    assert_eq!(
        first.archived_persistent_or_instance,
        second.archived_persistent_or_instance
    );
}

#[test]
fn entry_is_live_through_its_live_until_ledger() {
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

    advance_ledger(&env, ttl);
    assert_restore_gate_for(&env, &contract_id).expect("live_until ledger is still live");

    advance_ledger(&env, 1);
    let err = assert_restore_gate_for(&env, &contract_id)
        .expect_err("the next ledger archives the share entry");
    assert_eq!(err.archived_persistent_or_instance.len(), 1);
}

#[test]
fn instance_expiry_fails_the_gate() {
    let env = Env::default();
    set_testnet_ttl_defaults(&env);
    env.ledger()
        .with_mut(|info| info.sequence_number = 1_000_000);
    env.mock_all_auths();
    let contract_id = env.register(VaultBuggy, ());
    let client = VaultBuggyClient::new(&env, &contract_id);
    let user = Address::generate(&env);
    client.deposit(&user, &1_000);

    let instance_ttl = env.as_contract(&contract_id, || env.storage().instance().get_ttl());
    advance_ledger(&env, instance_ttl + 1);

    let err = assert_restore_gate_for(&env, &contract_id)
        .expect_err("an archived instance must fail the gate");
    assert!(
        err.archived_persistent_or_instance
            .iter()
            .any(|entry| entry.kind == "instance" || entry.kind == "code"),
        "{err}"
    );
}

#[test]
fn scan_contract_drops_another_contracts_code() {
    let env = Env::default();
    set_testnet_ttl_defaults(&env);
    env.mock_all_auths();
    let buggy = env.register(VaultBuggy, ());
    let fixed = env.register(VaultFixed, ());

    let all = scan(&env);
    let only_buggy = scan_contract(&env, &buggy);
    let only_fixed = scan_contract(&env, &fixed);

    let all_code = all
        .entries
        .iter()
        .filter(|entry| entry.kind == "code")
        .count();
    let buggy_code = only_buggy
        .entries
        .iter()
        .filter(|entry| entry.kind == "code")
        .count();
    let fixed_code = only_fixed
        .entries
        .iter()
        .filter(|entry| entry.kind == "code")
        .count();

    assert!(
        all_code >= 2,
        "two registered contracts should store two code entries, got {all_code}"
    );
    assert_eq!(
        buggy_code, 1,
        "scan_contract must keep only this contract's code"
    );
    assert_eq!(
        fixed_code, 1,
        "scan_contract must keep only this contract's code"
    );

    let buggy_id = buggy.to_string().to_string();
    assert!(only_buggy.entries.iter().all(|entry| {
        entry.kind == "code" || entry.contract.as_deref() == Some(buggy_id.as_str())
    }));
}

#[test]
fn expired_temporary_entry_does_not_fail_the_gate() {
    let (env, contract_id, user, client) = setup_buggy();
    client.deposit(&user, &1_000);
    env.as_contract(&contract_id, || {
        env.storage().instance().extend_ttl(200_000, 250_000);
        env.storage()
            .persistent()
            .extend_ttl(&DataKey::Shares(user.clone()), 200_000, 250_000);
        env.storage()
            .temporary()
            .set(&DataKey::Shares(user.clone()), &1_i128);
    });
    let temp_ttl = env.as_contract(&contract_id, || {
        env.storage()
            .temporary()
            .get_ttl(&DataKey::Shares(user.clone()))
    });
    advance_ledger(&env, temp_ttl + 1);

    assert_restore_gate_for(&env, &contract_id)
        .expect("temporary expiry is deletion, not a restore-list failure");
}
