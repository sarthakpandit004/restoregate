# RestoreGate UI

This Next.js app renders the recorded RestoreGate demo and the testnet evidence.

From the repository root:

```bash
cargo run -p restoregate -- demo --out evidence/demo-report.json
cp evidence/demo-report.json app/src/data/demo-report.json
cd app && npm install && npm run dev
```

Open http://localhost:3000.
