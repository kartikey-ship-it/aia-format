# AIA Distribution Strategy

This directory contains the go-to-market plan for the AIA format and toolchain.

---

## Channels Overview

| Channel | Owner | Status | Next Action |
|---------|-------|--------|-------------|
| GitHub Releases | @maintainer | Ready | Push v0.1.0 tag, attach binaries |
| crates.io | @maintainer | Ready | Publish `aia-core` → `aia-cli` → `aia-wasm` |
| Homebrew | @maintainer | Pending | Create `homebrew-tap` repo, submit formula |
| WinGet | @maintainer | Pending | Draft manifest YAMLs, open winget-pkgs PR |
| npm | @maintainer | Pending | Publish `@aia/viewer` and `@aia/parser` |
| PyPI | @maintainer | Pending | Build Python wrapper, configure trusted publishing |
| Docker / GHCR | @maintainer | Pending | Build Dockerfile, push to GitHub Container Registry |
| Social / Press | @maintainer | Pending | Finalize press kit, schedule launch posts |
| Web Playground | @maintainer | Pending | Deploy static viewer to GitHub Pages |

---

## Release Order

1. **Week 1** — GitHub Release + crates.io
2. **Week 2** — npm packages + Homebrew tap
3. **Week 3** — WinGet + PyPI
4. **Week 4** — Docker image + social launch + web playground

---

## Documentation Index

- [crates.io](crates-io.md) — Rust crate publishing
- [Homebrew](homebrew.md) — macOS package manager
- [WinGet](winget.md) — Windows package manager
- [npm](npm.md) — JavaScript / TypeScript packages
- [PyPI](pypi.md) — Python wrapper
- [Docker](docker.md) — Container image
- [Social](social.md) — Launch messaging
- [Web Playground](web-playground.md) — Browser-based viewer
- [ROADMAP](ROADMAP.md) — Detailed timeline

---

## Contact

For distribution questions, open an issue in the main `aia` repository.
