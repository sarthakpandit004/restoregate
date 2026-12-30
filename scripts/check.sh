#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

cargo test --workspace
cargo run -p restoregate -- demo --out evidence/demo-report.json
./scripts/verify-testnet.sh
