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
    xdr::{ContractDataDurability, ContractExecutable, Hash, LedgerEntryData, LedgerKey, ScVal},
    Address, Env,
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

fn is_archivable(entry: &EntryReport) -> bool {
    entry.kind == "instance"
        || entry.kind == "code"
        || entry.durability.as_deref() == Some("persistent")
}

fn finish_scan(ledger: u32, entries: Vec<EntryReport>) -> ScanReport {
    let archived_persistent_or_instance = entries
        .iter()
        .filter(|entry| entry.archived && is_archivable(entry))
        .cloned()
        .collect();
    ScanReport {
        ledger,
        entries,
        archived_persistent_or_instance,
    }
}

fn scan_entries(env: &Env, keep: impl Fn(&LedgerKey) -> bool) -> ScanReport {
    let ledger = env.ledger().sequence();
    let stored = env.host().get_stored_entries().expect("host storage map");

    let mut entries = Vec::new();
    for (key, value) in stored {
        if !keep(key.as_ref()) {
            continue;
        }
        let Some((entry, live_until)) = value else {
            continue;
        };
        let (kind, durability) = classify(key.as_ref(), &entry.data);
        if kind == "other" {
            continue;
        }
        let archived = live_until.is_some_and(|until| ledger > until);
        entries.push(EntryReport {
            kind,
            contract: contract_id_from_key(key.as_ref()),
            durability,
            live_until,
            archived,
        });
    }

    finish_scan(ledger, entries)
}

/// Wasm hash recorded on this contract's instance entry, if the instance is a
/// Wasm contract. Native test registrations still store a stand-in Wasm hash.
fn contract_wasm_hash(env: &Env, contract_id: &str) -> Option<Hash> {
    let stored = env.host().get_stored_entries().expect("host storage map");

    for (key, value) in stored {
        let LedgerKey::ContractData(data) = key.as_ref() else {
            continue;
        };
        if format!("{}", data.contract) != contract_id {
            continue;
        }
        if data.key != ScVal::LedgerKeyContractInstance {
            continue;
        }
        let Some((entry, _)) = value else {
            continue;
        };
        let LedgerEntryData::ContractData(body) = &entry.data else {
            continue;
        };
        if let ScVal::ContractInstance(instance) = &body.val {
            if let ContractExecutable::Wasm(hash) = &instance.executable {
                return Some(hash.clone());
            }
        }
    }
    None
}

/// Scan stored entries and mark persistent, instance, and code entries whose
/// `live_until` is strictly less than the current ledger as archived.
///
/// An entry is live through its `live_until` ledger, inclusive.
/// This read does not restore archived entries.
pub fn scan(env: &Env) -> ScanReport {
    scan_entries(env, |_| true)
}

/// Scan only the instance, code, and data entries that belong to `contract`.
///
/// Code entries are keyed by Wasm hash, not contract ID. This keeps the code
/// whose hash matches the contract instance, and drops every other contract's
/// code.
pub fn scan_contract(env: &Env, contract: &Address) -> ScanReport {
    let id = contract.to_string().to_string();
    let wasm_hash = contract_wasm_hash(env, &id);
    scan_entries(env, |key| match key {
        LedgerKey::ContractData(data) => format!("{}", data.contract) == id,
        LedgerKey::ContractCode(code) => wasm_hash.as_ref() == Some(&code.hash),
        _ => false,
    })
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

/// Same as [`assert_restore_gate`], limited to one contract's entries.
pub fn assert_restore_gate_for(env: &Env, contract: &Address) -> Result<ScanReport, ScanReport> {
    let report = scan_contract(env, contract);
    if report.archived_persistent_or_instance.is_empty() {
        Ok(report)
    } else {
        Err(report)
    }
}

impl core::fmt::Display for ScanReport {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if self.archived_persistent_or_instance.is_empty() {
            write!(
                f,
                "ledger {}: no archived persistent, instance, or code entries",
                self.ledger
            )
        } else {
            writeln!(
                f,
                "ledger {}: {} archived persistent, instance, or code entries",
                self.ledger,
                self.archived_persistent_or_instance.len()
            )?;
            for entry in &self.archived_persistent_or_instance {
                writeln!(
                    f,
                    "  {} {} live_until={:?} contract={:?}",
                    entry.kind,
                    entry.durability.as_deref().unwrap_or("-"),
                    entry.live_until,
                    entry.contract
                )?;
            }
            Ok(())
        }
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
