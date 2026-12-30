# RestoreGate

RestoreGate fails a Soroban unit test when persistent state is archived. The SDK test host would restore that entry on the next touch. The network would reject the same call unless the restore list includes the archived entry.

**Who it is for:** Soroban contract authors whose unit tests still pass after persistent expiry.

## Testnet

These vaults are live on Stellar testnet. The hashes prove deposit and withdraw while the entries are still live. They do not prove a live persistent expiry.

| Vault | Contract ID | Deposit | Withdraw |
| --- | --- | --- | --- |
| vault-buggy | [`CB5K4TIQTRA6TCC2HQUS4AZICNPEGODCMUZTRJFSUBBW2MAJWSHSE3T7`](https://stellar.expert/explorer/testnet/contract/CB5K4TIQTRA6TCC2HQUS4AZICNPEGODCMUZTRJFSUBBW2MAJWSHSE3T7) | [`977cf691266b37174fdc45224a2378d61d479e8c1c56ba0a6d55b0dd2c1a1fcc`](https://stellar.expert/explorer/testnet/tx/977cf691266b37174fdc45224a2378d61d479e8c1c56ba0a6d55b0dd2c1a1fcc) | [`0fada8cadb45291d8d5fbf1080085c65d8c3f1cf97eb6c225faf00003ca21002`](https://stellar.expert/explorer/testnet/tx/0fada8cadb45291d8d5fbf1080085c65d8c3f1cf97eb6c225faf00003ca21002) |
| vault-fixed | [`CA2JZMIOD5EBYSOZ6INKOYIJFGTNB2IBWRAIC2R23ZSCXNIKHV2RB7C3`](https://stellar.expert/explorer/testnet/contract/CA2JZMIOD5EBYSOZ6INKOYIJFGTNB2IBWRAIC2R23ZSCXNIKHV2RB7C3) | [`10ed81271de0d31557377526ed07fbd5529bef06987cac7f517f71f1bf84246f`](https://stellar.expert/explorer/testnet/tx/10ed81271de0d31557377526ed07fbd5529bef06987cac7f517f71f1bf84246f) | [`27959b0d3b1c3e54e13f79e09dc8eb88c5592035f5b91710c7c6058abd6bf84d`](https://stellar.expert/explorer/testnet/tx/27959b0d3b1c3e54e13f79e09dc8eb88c5592035f5b91710c7c6058abd6bf84d) |

Account: `GAIPTTXKEDXVVJXWCTYJSKJCNJ67OYG2FPLXEFZ3BDVGNP7SUZUSIJPH`

Full hashes, upload/deploy transactions, and Wasm hashes: [`evidence/testnet.json`](evidence/testnet.json). Re-check with `./scripts/verify-testnet.sh`.

## Run

```bash
cargo test --workspace
cargo run -p restoregate -- demo
```

Requirements: Rust stable and the `wasm32v1-none` target. No environment variables or secrets.

Expected results from the three core tests:

- `naive_withdraw_passes_after_persistent_expiry` **passes**. After the share TTL expires, `withdraw(400)` still returns `600` on the test host.
- `restoregate_fails_before_the_silent_restore` **fails the archived share**. `assert_restore_gate` errors because the share entry is archived.
- `get_ttl_after_expiry_hides_the_archive` **passes as a trap**. A scan before `get_ttl` sees the archive. After `get_ttl`, the entry is restored and a later scan no longer sees it.

`restoregate demo` prints a JSON report. For `vault-buggy`, `naive_test_passed` is `true` and `restoregate_passed` is `false`. For `vault-fixed`, both are `true`. The `get_ttl` step is marked `"passed": false` because that read hides the archive.

Use the gate in a contract test after moving the ledger and before any contract read:

```rust
restoregate::assert_restore_gate_for(&env, &contract_id)
    .expect("archived persistent state would fail on-network");
```

## Local stand-in address

Local tests and the demo register native contracts. The SDK test host then uses the stand-in address `CAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAD2KM`. That address is not a deployed contract. The deployed IDs are the testnet IDs above.

## Unfinished / mocked

- Persistent expiry runs on the local test host. Testnet `min_persistent_ttl` is 120960 ledgers, about 7 days, so a live persistent entry cannot expire on testnet before this deadline.
- Tests call `env.mock_all_auths()`.
- Native `env.register` uses test-host stand-in code, not the deployed Wasm.
- The Next.js app in `app/` is optional. It is not the judge path.
- RestoreGate does not submit restore transactions or extend TTL on-chain.

## Sources

- [State archival](https://developers.stellar.org/docs/learn/fundamentals/contract-development/storage/state-archival)
- [Test TTL extension](https://developers.stellar.org/docs/build/guides/archival/test-ttl-extension)
