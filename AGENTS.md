# RestoreGate

## How to run

```bash
cargo test --workspace
cargo run -p restoregate -- demo
```

No environment variables or secrets are required for the tests or the demo.

The Next.js app in `app/` is optional and is not the judge path.

## What judges should see

- `naive_withdraw_passes_after_persistent_expiry` passes.
- `restoregate_fails_before_the_silent_restore` fails the archived share entry.
- `get_ttl_after_expiry_hides_the_archive` shows why a later TTL read is too late.
- `scan_does_not_restore_an_archived_share_entry` shows the scan does not restore.
- `scan_contract_drops_another_contracts_code` shows the contract scan keeps only that contract's code.
- `fixed_vault_survives_the_same_ledger_jump` keeps the extended vault live.

## Testnet

See `evidence/testnet.json` for contract IDs and transaction hashes.

Do not treat the testnet vaults as expired. Testnet `min_persistent_ttl` is 120960 ledgers. The expiry case is local.

The address `CAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAD2KM` is the SDK test-host stand-in, not a deployed contract.

## Secrets

No secrets are required to run the tests or the demo. Testnet deploy uses a local Stellar CLI identity. Do not commit `~/.config/stellar/identity`.
