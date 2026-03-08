<p align="center">
  <h1 align="center">ZARIX Protocol</h1>
  <p align="center">
    <strong>Community-First Staking & Governance on Solana</strong>
  </p>
  <p align="center">
    <a href="https://solana.com"><img alt="Solana" src="https://img.shields.io/badge/Solana-v3.0-blueviolet?logo=solana&logoColor=white" /></a>
    <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/License-MIT-green.svg" /></a>
    <a href="https://www.rust-lang.org"><img alt="Rust" src="https://img.shields.io/badge/Rust-2021_Edition-orange?logo=rust&logoColor=white" /></a>
  </p>
</p>

---

ZARIX is a fully on-chain Solana program powering decentralized staking, LP gauge rewards, multi-category governance, treasury management, and airdrop distribution — all governed by the community.

> **Program ID:** `6uwVSD2u9FyZDPnyNPE8JeWyiwR2sy3ZexnVdfopXLVs`

## ✨ Core Features

| Module | Description |
|--------|-------------|
| **Staking** | Time-locked staking with configurable lock durations (1–7 years), governance voting power, and partial unstake support |
| **LP Gauge** | LP reward allocations with lock multipliers and gauge-based distribution |
| **Governance** | Multi-category on-chain governance with quorum validation, timelocks, and snapshot protection |
| **Treasury** | Ecosystem development & partnership fund management with monthly caps and governance-controlled releases |
| **Airdrop** | Merkle-proof based community airdrop with tiered allocation and claim window enforcement |

## 🏗️ Architecture

```
src/
├── lib.rs              # Entrypoint & module declarations
├── constants.rs        # Protocol configuration parameters
├── instruction.rs      # Instruction definitions (Borsh-serialized)
├── processor.rs        # Main instruction router
├── state.rs            # On-chain account structures
├── utils.rs            # Shared helper functions
├── staking/            # Staking handlers (stake, unstake, claim, extend)
├── lp_gauge/           # LP gauge reward handlers
├── governance/         # Proposal lifecycle (create, vote, execute, cancel)
├── treasury/           # Treasury release & budget management
└── airdrop/            # Airdrop initialization, claim & finalization

tests/
├── staking_tests.rs    # Staking integration tests
├── governance_tests.rs # Governance integration tests
├── lp_gauge_tests.rs   # LP gauge integration tests
├── treasury_tests.rs   # Treasury integration tests
├── airdrop_tests.rs    # Airdrop integration tests
├── token_tests.rs      # Token operation tests
├── utils_tests.rs      # Utility function tests
└── common/             # Shared test helpers
```

## 🔧 Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (see `rust-toolchain.toml` for exact version)
- [Solana CLI](https://docs.solanalabs.com/cli/install)

## 🚀 Getting Started

**Clone the repository:**

```bash
git clone https://github.com/zarix-protocol/zarix.git
cd zarix
```

**Build the program:**

```bash
cargo build-sbf
```

**Run the test suite:**

```bash
cargo test
```

**Run linting:**

```bash
cargo clippy --all-targets -- -D warnings
```

**Format code:**

```bash
cargo fmt
```

## 🔒 Security

ZARIX has been built with security-first principles:

- **Overflow protection** — All arithmetic uses checked operations
- **Authority validation** — Every privileged instruction validates signer authority
- **Snapshot protection** — Prevents governance manipulation via last-minute staking
- **Timelock enforcement** — Governance proposals require configurable cooldown periods
- **Replay protection** — Treasury and airdrop claims include replay guards
- **Rate limiting** — Monthly caps on treasury releases and partial unstakes

If you discover a vulnerability, please report it responsibly. See the [White Paper](white_paper.md) for full protocol details.

## 📄 Documentation

- [**White Paper**](white_paper.md) — Complete protocol specification, tokenomics, and governance model

## 📜 License

This project is licensed under the [MIT License](LICENSE).

---

<p align="center">
  Built with ❤️ on <a href="https://solana.com">Solana</a>
</p>
