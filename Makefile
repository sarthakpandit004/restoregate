.PHONY: test demo build ui

test:
	cargo test --workspace

demo:
	cargo run -p restoregate -- demo --out evidence/demo-report.json

build:
	stellar contract build

ui:
	cd app && npm install && npm run dev
