# Distribution Roadmap

## Timeline

### Week 1 — Foundation

| Day | Task | Output |
|-----|------|--------|
| Mon | Finalize `aia-core` API surface | Stable `lib.rs` |
| Tue | Run `cargo publish --dry-run` for all crates | Clean dry-run logs |
| Wed | Publish `aia-core` to crates.io | crates.io/crates/aia-core |
| Thu | Publish `aia-cli` and `aia-wasm` | crates.io/crates/aia-cli, aia-wasm |
| Fri | Create GitHub Release v0.1.0 | Tagged release + release notes |

### Week 2 — JavaScript & macOS

| Day | Task | Output |
|-----|------|--------|
| Mon | Publish `@aia/parser` to npm | npmjs.com/package/@aia/parser |
| Tue | Publish `@aia/viewer` to npm | npmjs.com/package/@aia/viewer |
| Wed | Create `homebrew-tap` repo | github.com/yourorg/homebrew-tap |
| Thu | Write and test Homebrew formula | `brew install yourorg/tap/aia` works |
| Fri | Build macOS universal binary | `aia-universal-macos` asset |

### Week 3 — Windows & Python

| Day | Task | Output |
|-----|------|--------|
| Mon | Draft WinGet manifest YAMLs | `YourOrg.AIA` installer package |
| Tue | Submit WinGet PR to `microsoft/winget-pkgs` | PR opened |
| Wed | Build Python wrapper (`aia-cli`) | `python/` directory ready |
| Thu | Configure PyPI trusted publishing | Publisher configured on pypi.org |
| Fri | Publish `aia-cli` to PyPI | pypi.org/project/aia-cli |

### Week 4+ — Containers, Web, Press

| Week | Task | Output |
|------|------|--------|
| W4 Mon | Build Dockerfile | `docker build` succeeds locally |
| W4 Tue | Publish Docker image to GHCR | `ghcr.io/yourorg/aia-toolchain:latest` |
| W4 Wed | Deploy web playground to GitHub Pages | aia-format.github.io/viewer/ live |
| W4 Thu | Finalize press kit (social.md) | Copy + assets ready |
| W4 Fri | **Launch Day** — HN, Twitter/X, LinkedIn | Initial buzz |
| W5+ | Monitor issues, respond to feedback | Issue triage, patch releases |

---

## Dependency Graph

```
Week 1:  aia-core ──► aia-cli ──► GitHub Release
                  ──► aia-wasm

Week 2:  GitHub Release ──► Homebrew formula (needs tarball)
                          ──► @aia/parser (needs parser source)
                          ──► @aia/viewer (needs @aia/parser)

Week 3:  GitHub Release ──► WinGet (needs Windows binary)
                          ──► PyPI (needs all binaries)

Week 4:  Docker image (needs aia-cli binary)
         Web playground (needs @aia/viewer + @aia/parser)
```

## Versioning Policy

All packages follow [Semantic Versioning](https://semver.org/):

- **Patch** (0.0.x) — Bug fixes, docs, CI
- **Minor** (0.x.0) — New features, backward-compatible changes
- **Major** (x.0.0) — Breaking changes

Release all packages in lockstep. A `v0.2.0` release means:
- `aia-core` 0.2.0
- `aia-cli` 0.2.0
- `aia-wasm` 0.2.0
- `@aia/parser` 0.2.0
- `@aia/viewer` 0.2.0
- `aia-cli` (PyPI) 0.2.0

## Rollback Plan

If a critical bug is found post-release:

1. ** crates.io**: Yank the affected version. Crates cannot be overwritten.
2. ** npm**: `npm unpublish @aia/package@version` (within 72h) or deprecate.
3. ** PyPI**: Yank the release. Cannot delete.
4. ** Homebrew / WinGet**: Update formula/manifest to point to patched version.
5. ** Docker**: Push a new `latest` pointing to the fixed tag, keep old tag immutable.
6. ** GitHub Release**: Edit release notes with "Known Issues" and link to patch.
