# .AIA — Compiled Interactive Document Format

<p align="center">
  <strong>A self-contained binary format that treats documents as applications.</strong>
</p>

<p align="center">
  <a href="./SPEC.md">Format Spec</a> ·
  <a href="./examples/">Examples</a> ·
  <a href="./CHANGELOG.md">Changelog</a> ·
  <a href="#install">Install</a> ·
  <a href="#license">License</a>
</p>

---

A `.AIA` file is a **polyglot** binary that is simultaneously:

- A **valid PDF** — opens in Preview, Acrobat, Chrome, any PDF reader
- An **interactive application** — opens in AIA viewers with full HTML/CSS/JS/wasm
- A **cryptographically verifiable** container — Ed25519-signed content with SHA-256 integrity

## Why AIA?

| Problem | How AIA solves it |
|---|---|
| Interactive reports get sent as dead PDFs that can't be clicked | PDF is the fallback; the interactive layer lives inside the same file |
| Web docs need a live server + internet | Everything is self-contained in one binary |
| AI-generated content has no provenance | Every .AIA can be signed and verified |
| Documents and apps are different file types | One format, two behaviors |

## Quick Start

### Install

```bash
# macOS / Linux
curl -fsSL https://aia-format.dev/install.sh | sh

# Or build from source
cargo install --path crates/aia-cli

# Or via Homebrew (coming soon)
brew install aia
```

### Create your first .AIA

```bash
# Write any HTML file
echo '<h1>Hello AIA</h1>' > index.html

# Pack it
aia pack --html index.html --title "My Report" --author "You" -o report.aia

# It opens as a PDF in any reader
open report.aia          # macOS: opens in Preview
xreader report.aia       # Linux: opens in xreader

# And opens as interactive in an AIA viewer
aia-viewer report.aia    # (or drag into https://aia-format.dev/viewer)
```

### CLI Commands

```bash
aia pack     --html index.html --css style.css --js app.js -o output.aia
aia inspect  report.aia             # Show metadata and sections
aia verify   report.aia             # Check checksums + signatures
aia extract  report.aia -o ./out/   # Unpack to files
aia keygen   -o signing-key.txt     # Generate Ed25519 key pair
aia sign     report.aia --key signing-key.txt --signer "Your Name"
```

### One-line pipeline: HTML → PDF → .AIA

```bash
./bin/aia-build --html report.html --title "Q3 Report" --author "Team" -o report.aia
```

## Format at a Glance

```
┌─────────────────────────────────────┐
│ %PDF-1.4                            │  ← Opens in every PDF reader
│ 1 0 obj << /Type /Catalog ... >>    │
│ ...                                 │
│ << /Length N >> stream              │
│   {interactive HTML + assets}       │  ← Hidden from PDF readers
│ endstream                           │
│ %%AIA-SECTIONS%% 02 {table} {data}  │  ← AIA-aware readers find this
│ xref / trailer / %%EOF              │
└─────────────────────────────────────┘
```

| Feature | Status |
|---|---|
| PDF polyglot (PDF + AIA in one file) | ✅ |
| Native AIA binary format | ✅ |
| SHA-256 section checksums | ✅ |
| Ed25519 signing & verification | ✅ |
| WebBundle (HTML/CSS/JS assets) | ✅ |
| WASM module support (spec) | ✅ |
| Desktop viewer (Tauri) | ✅ |
| Browser viewer (drop file) | ✅ |

See [SPEC.md](./SPEC.md) for the full byte-level specification.

## Project Structure

```
aia/
├── crates/
│   ├── aia-core/       # Binary format, PDF polyglot, signing
│   ├── aia-cli/        # Command-line toolchain
│   ├── aia-wasm/       # WASM bindings for browser parsers
│   └── aia-desktop/    # Tauri desktop viewer
├── viewer/             # TypeScript web viewer (Vite)
├── tools/              # html2pdf (Puppeteer renderer)
├── examples/           # Sample .AIA documents
└── SPEC.md             # Formal specification
```

## Build from Source

```bash
# Rust toolchain + Node.js required

# 1. Build Rust workspace
cargo build --release

# 2. Build viewer
cd viewer && npm install && npm run build

# 3. Build desktop app
cd ../crates/aia-desktop/src-tauri && cargo build --release

# 4. Run tests
cargo test --workspace
```

## Examples

| Example | What's inside |
|---|---|
| [01-hello-world](./examples/01-hello-world/) | Minimal static HTML → .AIA |
| [02-chart-demo](./examples/02-chart-demo/) | Interactive canvas chart with CSS/JS |
| [03-signed-doc](./examples/03-signed-doc/) | Ed25519-signed annual report |

## Security

- **Sandboxed execution**: Viewer renders content in a `sandbox="allow-scripts"` iframe with no network access
- **Trust badges**: Valid signatures show green; tampered files show red; unsigned shows yellow
- **Content integrity**: Every section has a SHA-256 checksum verified on load
- **Non-repudiation**: Ed25519 signatures prevent forged attribution

See [CONTRIBUTING.md](./CONTRIBUTING.md) for how to participate.

See [distribution/](./../distribution/) for the omnichannel release strategy.

## License

MIT — see [LICENSE](./LICENSE).
