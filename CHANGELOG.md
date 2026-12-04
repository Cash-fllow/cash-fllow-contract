# Changelog

## 2026-12-04 - Development cycle consolidation (contract)

### Fixed / Completed
- Verified and hardened repo validation scripts (`check_rust_modules.py`, `check_error_parity.py`) and made parity checks runnable from any working directory.
- Added `scripts/check_docs_links.py` and CI coverage for documentation link validation.
- Added fee/dispute regression tests (`contracts/cash-fllow/src/test_regressions.rs`) covering fee min/max/amount-cap behavior and dispute resolution/claim flows.
- Fixed documentation drift from the crate rename/layout (updated `contracts/README.md`, README build instructions, and deploy runbook artifact names/notes).
- Fixed stale metadata/icon references by adding a canonical repo icon (`docs/assets/cash-fllow-icon.png`) and aligning metadata docs/JSON.
- Confirmed metadata/homepage/icon URLs resolve (HTTP 200) and recorded `cargo audit` results (no unignored vulnerabilities; transitive advisories remain ignored per CI policy until SDK/toolchain upgrades).

### Build / Release readiness
- Optimized WASM build (release, `wasm32v1-none`, `wasm-opt -Oz`):
  - `target/wasm32v1-none/release/cash_fllow.wasm`: `138936` bytes
  - `target/wasm32v1-none/release/cash_fllow.opt.wasm`: `105190` bytes

### Validation (local)
- `cargo test --workspace` passed (including new regression tests)
- `cargo fmt --all -- --check` passed
- `cargo audit` (with CI ignore set) passed (warnings only; yanked crates noted)
- `python3 scripts/check_rust_modules.py` passed
- `python3 scripts/check_error_parity.py` passed
- `python3 scripts/check_docs_links.py` passed
