# Agent Guide for AIA

## Project Structure

```
aia/
├── crates/
│   ├── aia-core/       # Core format library
│   ├── aia-wasm/       # WASM bindings
│   ├── aia-cli/        # CLI toolchain
│   └── aia-desktop/    # Desktop viewer (Tauri)
├── viewer/             # TypeScript web viewer (Vite)
├── tools/              # html2pdf (Puppeteer)
├── examples/           # Sample .AIA documents
├── distribution/       # Omnichannel strategy (sibling directory)
├── Cargo.toml          # Workspace root
├── SPEC.md             # Formal byte-level specification
└── README.md           # Quick-start and overview
```

## Build

```bash
cargo build --release          # Rust workspace
cd viewer && npm ci && npm run build  # Viewer
```

## Test

```bash
cargo test --workspace
cargo clippy --workspace -- -D warnings
cargo build --target wasm32-unknown-unknown --release -p aia-wasm
```

## Key Crates

| Crate | Purpose |
|---|---|
| `aia-core` | Binary format, PDF polyglot, WebBundle, signing |
| `aia-wasm` | Browser WASM bindings |
| `aia-cli` | `pack`, `inspect`, `verify`, `extract`, `sign`, `keygen` |
| `aia-desktop` | Tauri desktop wrapper |

## Dependencies

- Rust toolchain (stable)
- Node.js 20+

## Conventions

- Rust 2021 edition throughout
- Clippy-strict: `cargo clippy --workspace -- -D warnings`
- Keep `Cargo.lock` tracked (binary/workspace project)
- Update both `aia-core` source and `SPEC.md` when changing binary layout

---

## Agent Operating Contract

This project is **fully managed by the agent** as a proxy to the human maintainer.

### What the Agent Does Autonomously

- Code changes, refactoring, bug fixes
- Test additions and CI/CD improvements
- Documentation updates (README, SPEC, CHANGELOG)
- Example generation and verification
- Build automation and release preparation
- Distribution channel setup (scripts, configs, templates)
- Dependency updates and security patches
- Monitoring CI status and fixing failures

### What Requires Human Action (Daily Check-in)

The agent will present **up to 5 items per day** that need manual intervention:

| # | Category | Examples |
|---|---|---|
| 1 | **Platform credentials** | crates.io API token, npm OTP, PyPI 2FA, Docker Hub login |
| 2 | **Domain / DNS** | Purchasing `aia-format.dev`, configuring Cloudflare, SSL certs |
| 3 | **Social / community** | Posting on HN/LinkedIn/X, responding to issues, AMA scheduling |
| 4 | **Legal / trademark** | Filing for trademark, IANA MIME type registration, patent review |
| 5 | **Financial / billing** | GitHub Sponsors setup, paid CI minutes, domain renewal |
| 6 | **Advisory decisions** | Spec v2 design, breaking changes, governance model |
| 7 | **Review & approval** | Merging sensitive PRs, security disclosures, key rotation |

### Communication Protocol

- **On every session start**: Agent prints current status — open issues, CI health, pending human items
- **On build failures**: Agent auto-investigates and fixes; escalates only if blocked
- **On release readiness**: Agent prepares release notes and asks for tag push confirmation
- **Daily digest** (if running autonomously): Agent leaves a `STATUS.md` note with the 5 items needing human attention

### Emergency Overrides

The human can override any agent decision with a direct command. The agent will comply immediately and log the override reason.
