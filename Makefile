.PHONY: test demo build ui check verify

test:
	cargo test --workspace

demo:
	cargo run -p restoregate -- demo --out evidence/demo-report.json

build:
	stellar contract build

ui:
	cd app && npm install && npm run dev

verify:
	./scripts/verify-testnet.sh

check:
	./scripts/check.sh
