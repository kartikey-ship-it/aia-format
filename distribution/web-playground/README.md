# AIA Web Playground

A single-page, zero-dependency browser viewer for `.AIA` files. Open compiled interactive documents directly in your browser without installing anything.

**Live demo:** [https://aia-format.dev](https://aia-format.dev)

---

## Features

- **Drag-and-drop** or click-to-browse to open any `.AIA` file
- **Privacy-first:** all parsing happens locally — your files never leave your device
- **Trust indicators:** visual badges for signed, unsigned, and tampered documents
- **Interactive + PDF toggle:** switch between the live web view and the PDF face
- **Cryptographic verification:** Ed25519 signature verification using the Web Crypto API
- **Sandboxed rendering:** every document runs in an isolated `<iframe>` with strict CSP

---

## Enabling GitHub Pages

### 1. Push this directory to a repository

Create a new repository (e.g. `aia-format/viewer`) and push the contents of this folder to the `main` branch.

```bash
git init
git add .
git commit -m "Initial web playground"
git remote add origin https://github.com/aia-format/viewer.git
git push -u origin main
```

### 2. Configure GitHub Pages in the repository

1. Go to **Settings → Pages** in your GitHub repository.
2. Under **Build and deployment** → **Source**, select **GitHub Actions**.
3. The `.github/workflows/pages.yml` workflow will run automatically on every push to `main`.

### 3. (Optional) Custom domain

If you own `aia-format.dev`:

1. In **Settings → Pages** → **Custom domain**, enter `aia-format.dev`.
2. Add a DNS `CNAME` record pointing `aia-format.dev` to `<user>.github.io` (or `<org>.github.io`).
3. The `CNAME` file in this directory is already set to `aia-format.dev`.

---

## Architecture

This playground is intentionally minimal:

- `index.html` — a single, self-contained file with all CSS and JavaScript inlined
- No build step, no external dependencies, no bundler
- Works when opened as `file://` or served from any static host

---

## Local Development

Because everything is in one file, local development is trivial:

```bash
# Open directly in your browser
open index.html

# Or serve with any static server
python3 -m http.server 8000
npx serve .
```

---

## License

Same as the main AIA project.
