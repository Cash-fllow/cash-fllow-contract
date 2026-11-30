# cash-fllow Contracts

Soroban smart contracts for the cash-fllow peer-to-peer marketplace on Stellar. The escrow contract holds buyer funds, enforces delivery-based release, handles disputes and applies configurable fees.

## Requirements

- Rust stable with `wasm32-unknown-unknown` and `wasm32v1-none` targets
- stellar-cli
- `wasm-opt` (optional, for optimized production builds)

## Quick start

```bash
git clone https://github.com/Cash-fllow/cash-fllow-contract.git
cd cash-fllow-contract
rustup target add wasm32-unknown-unknown wasm32v1-none
make test
make build
```

## Common commands

| Command | Purpose |
| --- | --- |
| `cargo test` | Run all workspace tests |
| `make build` | Build contracts with stellar-cli |
| `make build-prod` | Build optimized WASM artifacts |
| `make check` | Check formatting and compilation |
| `make fmt` | Format all Rust sources |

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
- [Contributing](./CONTRIBUTING.md)

## License

MIT. See [LICENSE](./LICENSE). Maintained by gbengaeben.
