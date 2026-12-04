# cash-fllow Contracts

Soroban smart contracts for the cash-fllow peer-to-peer marketplace on Stellar. The escrow contract holds buyer funds, enforces delivery-based release, handles disputes and applies configurable fees.

## Requirements

- Rust stable toolchain (`rustup`), with `wasm32v1-none` and `wasm32-unknown-unknown` targets
- `stellar-cli` (for `make build` / contract deploy workflows)
- `binaryen` (`wasm-opt`) for optimized production WASM builds
- Python 3 (for repository validation scripts)

## Quick start

```bash
git clone https://github.com/Cash-fllow/cash-fllow-contract.git
cd cash-fllow-contract
rustup target add wasm32v1-none wasm32-unknown-unknown
make test
make build-prod
```

## Common commands

| Command | Purpose |
| --- | --- |
| `cargo test` | Run all workspace tests |
| `make build` | Build contracts with stellar-cli |
| `make build-prod` | Build optimized WASM artifacts (includes `wasm-opt`) |
| `make check` | Check formatting, clippy, and compilation |
| `make fmt` | Format all Rust sources |
| `make verify` | Run local validation (fmt, clippy, tests, scripts, parity, WASM build) |

## Layout

```
contracts/
  cash-fllow/       Escrow contract (admin, escrow, fees, lifecycle, mediation)
sdk/                TypeScript types and error-code helpers
docs/               Deployment, error codes and fee documentation
scripts/            Build and validation helpers
```

## Documentation

- [Deploy to testnet](./docs/deploy-testnet.md)
- [Error codes](./docs/error-codes.md)
- [Fee calculation](./docs/fee-calculation-fixes.md)
- [Contract overview](./contracts/README.md)
- [Development cycle](./DEVELOPMENT_CYCLE.md)
- [Contributing](./CONTRIBUTING.md)

## Development cycle

This repository follows the one-week plan in [DEVELOPMENT_CYCLE.md](./DEVELOPMENT_CYCLE.md). Day 1 recorded a broken README link to the fee doc (fixed in that commit). The current baseline keeps CI/script checks green and tracks remaining cycle work through GitHub issues.

## License

MIT. See [LICENSE](./LICENSE). Maintained by gbengaeben.
