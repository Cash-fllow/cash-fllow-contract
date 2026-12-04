.PHONY: build test fmt check lint verify clean build-prod

# Build all contracts in the workspace (stellar-cli)
build:
	stellar contract build

# Build all contracts with production WASM optimization
build-prod:
	./scripts/build_wasm.sh

# Run all unit tests across the workspace
test:
	cargo test

# Format all source files
fmt:
	cargo fmt --all

# Lint (deny warnings, matches CI)
lint:
	cargo clippy --all-targets -- -D warnings

# Check formatting, lint, and compilation without producing artifacts
check:
	cargo fmt --all -- --check
	cargo clippy --all-targets -- -D warnings
	cargo check

# Local validation bundle (no secrets/network required beyond cargo deps)
verify:
	cargo fmt --all -- --check
	cargo clippy --all-targets -- -D warnings
	cargo test --workspace
	python3 scripts/check_rust_modules.py
	python3 scripts/check_error_parity.py
	python3 scripts/check_docs_links.py
	./scripts/build_wasm.sh --no-optimize

# Remove build artifacts
clean:
	cargo clean
