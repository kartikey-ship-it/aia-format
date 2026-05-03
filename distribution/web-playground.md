# Web Playground

A static, browser-based viewer for AIA documents. Zero installation required — users open `.aia` files directly in the browser.

## URL

**https://aia-format.github.io/viewer/**

## Goals

- Allow anyone to preview an AIA file without installing software
- Demonstrate the `@aia/viewer` npm package in production
- Serve as a marketing and onboarding tool

## Architecture

```
web-playground/
├── index.html          # Shell page
├── main.tsx            # React app entrypoint
├── App.tsx             # File drop + viewer integration
├── aia-viewer/         # Local dev copy of @aia/viewer (or npm-linked)
└── public/
    └── examples/
        └── sample.aia  # Demo file pre-loaded
```

## File Drop UX

1. User visits `https://aia-format.github.io/viewer/`
2. Sees a drop zone: "Drop an `.aia` file here or click to browse"
3. File is read client-side (no server upload)
4. `@aia/viewer` renders the document inline
5. Optional: show parsed metadata, provenance, and raw structure tabs

## GitHub Pages Configuration

### Repo Setup

Host the playground in a dedicated repo: `aia-format/viewer`

```yaml
# .github/workflows/pages.yml
name: Deploy to GitHub Pages
on:
  push:
    branches: [main]
jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-node@v4
        with:
          node-version: 20
      - run: npm ci
      - run: npm run build
      - uses: actions/upload-pages-artifact@v3
        with:
          path: ./dist

  deploy:
    needs: build
    runs-on: ubuntu-latest
    permissions:
      pages: write
      id-token: write
    environment:
      name: github-pages
      url: ${{ steps.deployment.outputs.page_url }}
    steps:
      - uses: actions/deploy-pages@v4
        id: deployment
`

### Pages Settings

In the `aia-format/viewer` repo:
- **Settings → Pages → Build source:** GitHub Actions
- **Custom domain:** (optional) `viewer.aia.sh` → configure DNS CNAME

## Integration with `@aia/viewer`

The playground should consume `@aia/viewer` just like any downstream consumer:

```bash
npm install @aia/viewer @aia/parser
```

This dogfoods the npm package and ensures the playground stays in sync with releases.

## Future Enhancements

- [ ] URL parameter loading: `?url=https://example.com/doc.aia`
- [ ] Share button: generate a permalink with base64-encoded file
- [ ] Side-by-side PDF + structured view
- [ ] Mobile responsiveness
