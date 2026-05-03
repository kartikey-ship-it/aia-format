# Agent Guide for AIA

## Project Structure

```
aia/
├── crates/
│   ├── aia-core/           # Core format library (binary format, PDF polyglot, WebBundle, signing)
│   ├── aia-wasm/           # WASM bindings for browser usage
│   ├── aia-cli/            # Command-line tool
│   └── aia-desktop/        # Desktop application (Tauri)
├── viewer/                 # TypeScript web viewer (Vite)
├── tools/                  # Supporting Node.js tooling
├── bin/                    # Scripts / helpers
├── Cargo.toml              # Workspace root
└── README.md               # Format spec and quick-start
```

## Build

```bash
# Full release build of the Rust workspace
cargo build --release
```

## Test

```bash
# Run the Rust test suite across all workspace members
cargo test
```

## Viewer Build

```bash
cd viewer
npm install
npm run build
```

## Key Crates and Their Purposes

| Crate        | Purpose                                                          |
|--------------|------------------------------------------------------------------|
| `aia-core`   | Binary format definitions, PDF polyglot builder, WebBundle handler, hashing / signing / verification |
| `aia-wasm`   | WASM exports of core functionality for in-browser viewers        |
| `aia-cli`    | `pack`, `inspect`, `verify`, `extract` commands                  |
| `aia-desktop`| Tauri-based desktop viewer wrapper                               |

## Dependencies

- **Rust toolchain** (stable): for all crates and the CLI.
- **Node.js**: for `viewer/` (Vite) and `tools/`.

## Conventions

- Rust **2021 edition** throughout the workspace.
- Clippy-strict where possible (`cargo clippy -- -D warnings`).
- Keep workspace `Cargo.lock` tracked (this is a binary/workspace project).

## Notes

- The `.AIA` binary format spec lives in `SPEC.md`.
- The high-level intro and quick-start live in `README.md`.
- When touching the binary layout or section types, update both `aia-core` and `SPEC.md`.
