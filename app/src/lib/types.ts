export type EntryReport = {
  kind: string;
  contract: string | null;
  durability: string | null;
  live_until: number | null;
  archived: boolean;
};

export type ScanReport = {
  ledger: number;
  entries: EntryReport[];
  archived_persistent_or_instance: EntryReport[];
};

export type DemoStep = {
  name: string;
  passed: boolean;
  detail: string;
};

export type VaultDemo = {
  vault: string;
  naive_test_passed: boolean;
  restoregate_passed: boolean;
  shares_after_naive_withdraw: number;
  ttl_after_naive_withdraw: number | null;
  scan_before_call: ScanReport;
  steps: DemoStep[];
};

export type DemoReport = {
  title: string;
  network_rule: string;
  test_host_rule: string;
  buggy: VaultDemo;
  fixed: VaultDemo;
};

export type VaultEvidence = {
  contract_id: string;
  wasm_hash: string;
  lab: string;
  upload_tx: string;
  deploy_tx: string;
  deposit_tx: string;
  withdraw_tx: string;
  deposit_amount: number;
  withdraw_amount: number;
  shares_after: number;
};

export type TestnetEvidence = {
  network: string;
  rpc: string;
  protocol_version: number;
  recorded_at: string;
  latest_ledger_at_record: number;
  account: string;
  ttl_settings: {
    min_persistent_ttl: number;
    min_temporary_ttl: number;
    max_entry_ttl: number;
    source: string;
  };
  honest_limit: string;
  vault_buggy: VaultEvidence;
  vault_fixed: VaultEvidence;
};
