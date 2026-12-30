//! RestoreGate inspects Soroban ledger entries without touching them.
//!
//! The SDK test host silently restores an expired persistent entry the next
//! time a contract reads it. The network does not: a transaction that omits
//! the archived entry from its restore list fails before the contract runs.
//! `get_ttl` also restores the entry, so a test that reads TTL after the
//! ledger moves cannot see the expiry.
//!
//! This crate reads `live_until` from the host storage map, which does not
//! restore anything.

use serde::{Deserialize, Serialize};
use soroban_sdk::{
    testutils::Ledger as _,
    xdr::{ContractDataDurability, LedgerEntryData, LedgerKey, ScVal},
    Env,
};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct EntryReport {
    pub kind: String,
    pub contract: Option<String>,
    pub durability: Option<String>,
    pub live_until: Option<u32>,
    pub archived: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScanReport {
    pub ledger: u32,
    pub entries: Vec<EntryReport>,
    pub archived_persistent_or_instance: Vec<EntryReport>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DemoStep {
    pub name: String,
    pub passed: bool,
    pub detail: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DemoReport {
    pub title: String,
    pub network_rule: String,
    pub test_host_rule: String,
    pub buggy: VaultDemo,
    pub fixed: VaultDemo,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct VaultDemo {
    pub vault: String,
    pub naive_test_passed: bool,
    pub restoregate_passed: bool,
    pub shares_after_naive_withdraw: i128,
    pub ttl_after_naive_withdraw: Option<u32>,
    pub scan_before_call: ScanReport,
    pub steps: Vec<DemoStep>,
}

fn contract_id_from_key(key: &LedgerKey) -> Option<String> {
    match key {
        LedgerKey::ContractData(data) => Some(format!("{}", data.contract)),
        LedgerKey::ContractCode(_) => None,
        _ => None,
    }
}

fn classify(key: &LedgerKey, entry: &LedgerEntryData) -> (String, Option<String>) {
    match (key, entry) {
        (LedgerKey::ContractData(data), LedgerEntryData::ContractData(body)) => {
            let durability = match body.durability {
                ContractDataDurability::Persistent => "persistent",
                ContractDataDurability::Temporary => "temporary",
            };
            let kind = match &body.key {
                ScVal::LedgerKeyContractInstance => "instance",
                _ => "contract_data",
            };
            let _ = data;
            (kind.to_string(), Some(durability.to_string()))
        }
        (LedgerKey::ContractCode(_), _) => ("code".to_string(), None),
        _ => ("other".to_string(), None),
    }
}

/// Scan stored entries and mark persistent, instance, and code entries whose
/// `live_until` is strictly less than the current ledger as archived.
///
/// An entry is live through its `live_until` ledger, inclusive.
pub fn scan(env: &Env) -> ScanReport {
    let ledger = env.ledger().sequence();
    let stored = env
        .host()
        .get_stored_entries()
        .expect("host storage map");

    let mut entries = Vec::new();
    for (key, value) in stored {
        let Some((entry, live_until)) = value else {
            continue;
        };
        let (kind, durability) = classify(key.as_ref(), &entry.data);
        if kind == "other" {
            continue;
        }
        let archived = match (durability.as_deref(), live_until) {
            (Some("temporary"), Some(until)) => ledger > until,
            (Some("persistent"), Some(until)) => ledger > until,
            (None, Some(until)) if kind == "code" || kind == "instance" => ledger > until,
            (_, Some(until)) if kind == "instance" => ledger > until,
            _ => false,
        };
        entries.push(EntryReport {
            kind,
            contract: contract_id_from_key(key.as_ref()),
            durability,
            live_until,
            archived,
        });
    }

    let archived_persistent_or_instance = entries
        .iter()
        .filter(|e| {
            e.archived
                && (e.kind == "instance"
                    || e.kind == "code"
                    || e.durability.as_deref() == Some("persistent"))
        })
        .cloned()
        .collect();

    ScanReport {
        ledger,
        entries,
        archived_persistent_or_instance,
    }
}

/// Network restore-list rule: if any persistent, instance, or code entry is
/// archived, a transaction that does not restore it fails before the contract
/// runs. The test host would restore it silently, so this assertion is the
/// gate the unit test is missing.
pub fn assert_restore_gate(env: &Env) -> Result<ScanReport, ScanReport> {
    let report = scan(env);
    if report.archived_persistent_or_instance.is_empty() {
        Ok(report)
    } else {
        Err(report)
    }
}

pub fn advance_ledger(env: &Env, ledgers: u32) {
    env.ledger().with_mut(|info| {
        info.sequence_number = info.sequence_number.saturating_add(ledgers);
    });
}

pub fn set_testnet_ttl_defaults(env: &Env) {
    env.ledger().with_mut(|info| {
        info.min_persistent_entry_ttl = 120_960;
        info.min_temp_entry_ttl = 720;
        info.max_entry_ttl = 3_110_400;
    });
}

mod demo;
pub use demo::run_demo;

#[cfg(test)]
mod tests;
