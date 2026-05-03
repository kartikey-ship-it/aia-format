# Publishing to crates.io

## Crate Dependency Graph

```
aia-core  ( publish first  )
   |
   +-- aia-cli  ( publish second )
   |
   +-- aia-wasm ( publish third  )
```

## 1. Prepare `aia-core`

Ensure `aia-core/Cargo.toml` is correct:

```toml
[package]
name = "aia-core"
version = "0.1.0"
edition = "2021"
authors = ["Your Name <you@example.com>"]
description = "Core library for the AIA document format"
license = "MIT OR Apache-2.0"
repository = "https://github.com/yourorg/aia"
keywords = ["aia", "document", "format", "pdf", "html"]
categories = ["encoding", "parser-implementations"]
```

## 2. Dry-Run Publish

```bash
cd aia-core
cargo publish --dry-run
```

Fix any errors before proceeding.

## 3. Bump Version (if needed)

```bash
cd aia-core
cargo bump patch   # or minor / major
# or manually edit Cargo.toml
```

## 4. Publish `aia-core`

```bash
cd aia-core
cargo publish
```

Wait for crates.io to index (usually < 5 min).

## 5. Update Downstream Dependencies

In `aia-cli/Cargo.toml` and `aia-wasm/Cargo.toml`, pin the exact published version:

```toml
[dependencies]
aia-core = "0.1.0"
```

## 6. Publish `aia-cli`

```bash
cd aia-cli
cargo publish --dry-run
cargo publish
```

## 7. Publish `aia-wasm`

```bash
cd aia-wasm
cargo publish --dry-run
cargo publish
```

## 8. Tag Release

```bash
git tag -a v0.1.0 -m "Release v0.1.0"
git push origin v0.1.0
```

## 9. GitHub Release

Create a release from the tag and attach pre-built binaries for major platforms.

## CI Automation

Add this to `.github/workflows/publish-crates.yml`:

```yaml
name: Publish to crates.io
on:
  push:
    tags:
      - 'v*'
jobs:
  publish:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - run: cargo publish -p aia-core
        env:
          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}
      - run: sleep 60
      - run: cargo publish -p aia-cli
        env:
          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}
      - run: cargo publish -p aia-wasm
        env:
          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}
```
