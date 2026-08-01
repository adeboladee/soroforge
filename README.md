# SoroForge

**SoroForge** is a command-line interface (CLI) tool built in Go that automates the scaffolding of modular, production-ready Soroban smart contract projects for the Stellar ecosystem.

Instead of writing repetitive boilerplate or managing single-file smart contracts, SoroForge instantly generates clean, multi-file Rust workspaces optimized for specific DeFi patterns, complete with storage isolation, event publishing, and built-in testing suites.

---

## Features

- **Modular Architecture:** Automatically generates well-organized smart contract directories separating business logic (`contract.rs`), state persistence (`storage.rs`), event handling (`events.rs`), and unit testing (`test.rs`).
- **Embedded Templates:** Ships with a robust, production-ready **Basic Token (SEP-41 compliant)** template bundled directly into the binary using Go's `embed` package.
- **Dynamic Workspace Configuration:** Automatically updates project manifests (`Cargo.toml`) with user-defined project names and required Soroban optimization profiles.
- **Instant Testing:** Scaffolds out-of-the-box unit tests utilizing the Soroban SDK mock environment so developers can immediately verify code with `cargo test`.

---

## Installation & Setup

1. **Clone the repository:**

    ```bash
    git clone https://github.com/adeboladee/soroforge.git
    cd soroforge
    ```

2. **Build the CLI binary:**

    ```bash
    go build -o soroforge
    ```

3. **(Optional) Add to your local path** or run it directly as `./soroforge`.

---

## Usage

To generate a brand-new Soroban smart contract project, use the `new` command followed by your project name and template flag:

```bash
soroforge new <project-name> --template token
```

### Example

```bash
soroforge new my-token --template token
```

This will create a folder structure like this:

```text
my-token/
├── Cargo.toml
└── src/
    ├── contract.rs
    ├── events.rs
    ├── lib.rs
    ├── storage.rs
    └── test.rs
```

### Running Tests

Navigate into your newly forged project directory and run the test suite:

```bash
cd my-token
cargo test
```

---

## Community & Contributing (Drips Wave)

SoroForge is an open-source project designed to grow through community contributions via the Drips Wave program. We welcome developers to help expand our template ecosystem.

### Contribution Roadmap / Open Issues

- **Add AMM Template:** Build a constant-function liquidity pool template.
- **Add Escrow Template:** Implement time-locked or conditional deposit contracts.
- **Add NFT Template:** Create standard digital collectible and non-fungible token structures.
- **Cobra CLI Upgrade:** Transition argument parsing to `spf13/cobra` for advanced flags and help menus.
- **Add Multi-Sig Wallet Template:** Implement a multi-signature wallet contract under `templates/multisig/` allowing multiple owners to approve transactions and manage shared funds.
- **Add Token Vesting Template:** Create a vesting schedule contract under `templates/vesting/` that locks tokens and releases them linearly over time based on ledger timestamps.
- **Add Staking Pool Template:** Build a yield-generating staking contract under `templates/staking/` where users can deposit native or custom tokens to earn rewards.
- **Add Automated Git Initialization:** Update the Go generator logic so it automatically runs `git init` inside newly scaffolded project folders.
- **Add Interactive CLI Prompting:** Integrate `survey` or `huh` packages so users can run `soroforge new` interactively instead of typing command-line flags.
