# Contributing to AIA

Thank you for your interest in contributing!

## Getting Started

AIA is a Rust workspace with a TypeScript viewer and tooling.

- **Rust toolchain:** Install via [rustup](https://rustup.rs/) (stable channel).
- **Node.js:** Required for the viewer and tools. We recommend the latest LTS version.

Quick setup:

```bash
# Build the Rust workspace
cargo build --release

# Install viewer dependencies and build
cd viewer && npm install && npm run build
```

## Code Style

- **Rust:** Run `cargo fmt` and `cargo clippy` before committing. Aim for a clippy-clean build (`cargo clippy -- -D warnings`).
- **TypeScript / JavaScript:** Run `npx prettier --write .` in the `viewer/` and `tools/` directories. The project uses Prettier defaults.

## Pull Requests

1. Branch from `main`.
2. Make one logical change per PR — keep the diff focused.
3. Add tests for new functionality.
4. Ensure CI passes (`cargo test`, `cargo clippy`, viewer build).
5. Request a review when ready.

## Proposing Spec Changes

Changes to the `.AIA` binary format or the specification should start with an **issue** labeled `spec-discussion`. Open a discussion referencing `SPEC.md` (or the format section of `README.md`) and describe:

- The problem you're solving.
- The proposed change to the binary layout, section types, or semantics.
- Backward compatibility considerations.

Once consensus is reached, open a PR updating the spec and any affected crates.

## Release Process

1. Update `CHANGELOG.md` with the new version, date, and changes.
2. Bump version numbers in relevant `Cargo.toml` and `package.json` files.
3. Ensure all tests pass and the viewer builds cleanly.
4. Tag the release: `git tag -a vX.Y.Z -m "Release X.Y.Z"`.
5. Push the tag: `git push origin vX.Y.Z`.
6. Publish artifacts and release notes.
