use crate::{advance_ledger, scan, set_testnet_ttl_defaults, DemoReport, DemoStep, ScanReport, VaultDemo};
use soroban_sdk::{
    testutils::{storage::Persistent as _, Address as _, Ledger as _},
    Address, Env,
};
use vault_buggy::{VaultBuggy, VaultBuggyClient};
use vault_fixed::{VaultFixed, VaultFixedClient};

fn vault_scan(env: &Env, contract: &Address) -> ScanReport {
    let mut report = scan(env);
    let id = contract.to_string().to_string();
    report.entries.retain(|entry| {
        entry.kind == "code" || entry.contract.as_deref() == Some(id.as_str())
    });
    report.archived_persistent_or_instance.retain(|entry| {
        entry.kind == "code" || entry.contract.as_deref() == Some(id.as_str())
    });
    report
}

fn keep_instance_alive(env: &Env, contract: &Address) {
    env.as_contract(contract, || {
        env.storage().instance().extend_ttl(200_000, 250_000);
    });
}

fn run_buggy() -> VaultDemo {
    let env = Env::default();
    set_testnet_ttl_defaults(&env);
    env.ledger().with_mut(|info| {
        info.sequence_number = 1_000_000;
    });
    env.mock_all_auths();

    let contract_id = env.register(VaultBuggy, ());
    let client = VaultBuggyClient::new(&env, &contract_id);
    let user = Address::generate(&env);

    let deposited = client.deposit(&user, &1_000);
    keep_instance_alive(&env, &contract_id);

    let ttl_before = env.as_contract(&contract_id, || {
        env.storage()
            .persistent()
            .get_ttl(&vault_buggy::DataKey::Shares(user.clone()))
    });

    advance_ledger(&env, ttl_before + 1);
    let scan_before_call = vault_scan(&env, &contract_id);

    // Naive assertion: the withdraw returns the remaining shares.
    // On the test host this succeeds because the expired entry is restored.
    let remaining = client.withdraw(&user, &400);
    let naive_test_passed = remaining == 600 && deposited == 1_000;

    let ttl_after = env.as_contract(&contract_id, || {
        env.storage()
            .persistent()
            .get_ttl(&vault_buggy::DataKey::Shares(user.clone()))
    });

    let restoregate_passed = scan_before_call
        .archived_persistent_or_instance
        .is_empty();

    VaultDemo {
        vault: "vault-buggy".into(),
        naive_test_passed,
        restoregate_passed,
        shares_after_naive_withdraw: remaining,
        ttl_after_naive_withdraw: Some(ttl_after),
        scan_before_call,
        steps: vec![
            DemoStep {
                name: "deposit 1000".into(),
                passed: deposited == 1_000,
                detail: format!("shares after deposit: {deposited}"),
            },
            DemoStep {
                name: "advance ledger past share TTL".into(),
                passed: true,
                detail: format!("share TTL before the move: {ttl_before} ledgers"),
            },
            DemoStep {
                name: "naive withdraw assertion".into(),
                passed: naive_test_passed,
                detail: "withdraw(400) returned 600 on the test host".into(),
            },
            DemoStep {
                name: "RestoreGate scan before the call".into(),
                passed: restoregate_passed,
                detail: "archived persistent share entry detected without restoring it".into(),
            },
            DemoStep {
                name: "get_ttl after the naive call".into(),
                passed: true,
                detail: format!(
                    "TTL now {ttl_after}: the read restored the entry and hid the expiry"
                ),
            },
        ],
    }
}

fn run_fixed() -> VaultDemo {
    let env = Env::default();
    set_testnet_ttl_defaults(&env);
    env.ledger().with_mut(|info| {
        info.sequence_number = 1_000_000;
        // The fixed vault bumps to 120 days. Testnet max is 180 days, so this fits.
        info.max_entry_ttl = 3_110_400;
    });
    env.mock_all_auths();

    let contract_id = env.register(VaultFixed, ());
    let client = VaultFixedClient::new(&env, &contract_id);
    let user = Address::generate(&env);

    let deposited = client.deposit(&user, &1_000);
    let ttl_before = env.as_contract(&contract_id, || {
        env.storage()
            .persistent()
            .get_ttl(&vault_fixed::DataKey::Shares(user.clone()))
    });

    // Same ledger jump that expired the buggy vault.
    advance_ledger(&env, 120_960);
    let scan_before_call = vault_scan(&env, &contract_id);
    let remaining = client.withdraw(&user, &400);
    let naive_test_passed = remaining == 600 && deposited == 1_000;
    let restoregate_passed = scan_before_call
        .archived_persistent_or_instance
        .is_empty();

    VaultDemo {
        vault: "vault-fixed".into(),
        naive_test_passed,
        restoregate_passed,
        shares_after_naive_withdraw: remaining,
        ttl_after_naive_withdraw: Some(ttl_before.saturating_sub(120_960)),
        scan_before_call,
        steps: vec![
            DemoStep {
                name: "deposit 1000 and extend TTL".into(),
                passed: deposited == 1_000,
                detail: format!("share TTL after deposit: {ttl_before} ledgers"),
            },
            DemoStep {
                name: "advance the same 120960 ledgers".into(),
                passed: true,
                detail: "fixed vault still live because deposit extended TTL".into(),
            },
            DemoStep {
                name: "naive withdraw assertion".into(),
                passed: naive_test_passed,
                detail: format!("withdraw(400) returned {remaining}"),
            },
            DemoStep {
                name: "RestoreGate scan before the call".into(),
                passed: restoregate_passed,
                detail: "no archived persistent or instance entries".into(),
            },
        ],
    }
}

pub fn run_demo() -> DemoReport {
    DemoReport {
        title: "RestoreGate false-pass demo".into(),
        network_rule: "An archived persistent or instance entry is restored only when the transaction lists it. Otherwise the transaction fails before the contract runs.".into(),
        test_host_rule: "The SDK test host restores an expired persistent entry when the next call touches it. A test that only checks the return value still passes.".into(),
        buggy: run_buggy(),
        fixed: run_fixed(),
    }
}
