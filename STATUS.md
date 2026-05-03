# Daily Status Tracker

Updated: 2026-05-03

## Health

| Component | Status |
|---|---|
| GitHub repo | ✅ Live — https://github.com/kartikey-ship-it/aia-format |
| Release v1.0.0 | ✅ Tagged, binaries uploaded (Linux, macOS, Windows, viewer dist) |
| CI workflows | 🔄 CI fix pushed — excluded aia-desktop from test job; separated concerns |
| Examples | ✅ 3 verified .AIA files |
| SPEC.md | ✅ Published |

## Root Cause Analysis: Why CI Failed

### `cargo test --workspace`
- On Ubuntu: tried to build `aia-desktop` which depends on `libwebkit2gtk-4.1-dev`, `libgtk-3-dev` — not installed in test job
- On Windows: tauri build script (`build.rs`) failed because `viewer/dist` didn't exist
- On macOS: succeeded (system deps were pre-installed)

**Fix:** Changed to `cargo test -p aia-core -p aia-cli -p aia-wasm` — desktop has its own build job with viewer dist artifact + system deps.

### `cargo build --release` in desktop job
- Same root cause: `viewer/dist` missing

**Fix:** Added `needs: build-viewer` and artifact download/upload between jobs.

## Items Requiring Human Action (Daily Check-in)

| # | Item | Category | Why it needs you | Effort |
|---|---|---|---|---|
| 1 | **Buy domain** `aia-format.dev` | Domain/DNS | Registrar account + payment. Agent cannot purchase. | 5 min + $12/yr |
| 2 | **Set up GitHub Pages** for web playground | Hosting | Enable in repo Settings → Pages → Source = GitHub Actions | 2 min |
| 3 | **crates.io auth token** | Credentials | Add `CARGO_REGISTRY_TOKEN` secret to repo for automated publish | 5 min |
| 4 | **npm auth token** | Credentials | Add `NPM_TOKEN` secret to repo for `@aia/*` publish | 5 min |
| 5 | **Create `homebrew-aia` repo** | Repository | Push formula to `kartikey-ship-it/homebrew-aia` so `brew tap` works | 5 min |

## Agent-Completed (No Human Action Needed)

- ✅ All code fixes (tests, warnings, WASM build)
- ✅ All documentation (README, SPEC, CONTRIBUTING, CHANGELOG, AGENTS)
- ✅ .gitignore, LICENSE
- ✅ CI/CD workflows (ci.yml, release.yml) — FIXED for desktop deps + viewer artifact
- ✅ 3 example .AIA documents
- ✅ Homebrew formula draft
- ✅ npm package scaffolding (`@aia/parser`, `@aia/viewer`)
- ✅ Dockerfile + docker-compose
- ✅ Web playground (self-contained HTML)
- ✅ Distribution strategy docs (crates-io, npm, pypi, winget, docker, social, web-playground, ROADMAP)
- ✅ aia-publish.sh one-command script
- ✅ STATUS.md daily tracker

## Next Session Plan

When you return, I'll:
1. Monitor CI run after the latest fix push
2. Add `distribution/` folder to the repo (currently sibling, needs to be inside)
3. Set up the web playground on GitHub Pages (waiting on #2 above)
4. Publish crates to crates.io (waiting on #3 above)
5. Publish packages to npm (waiting on #4 above)

## Notes

- CI fix pushed: desktop excluded from workspace tests; viewer artifact passed to desktop build job
- Linux desktop deps added: `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libappindicator3-dev`, `librsvg2-dev`, `patchelf`
