# npm Distribution

JavaScript/TypeScript is a primary target for AIA adoption. We publish two scoped packages under the `@aia` namespace.

## Packages

### `@aia/parser`

- **Purpose:** Pure TypeScript parser for the AIA format
- **Zero dependencies on WASM / Rust** — works in any JS environment (Node, browser, Deno, Bun)
- **API:** `parseAIA(source: string): AIADocument`, `serializeAIA(doc: AIADocument): string`
- **Use case:** Build tools, linters, server-side processing, quick validation

### `@aia/viewer`

- **Purpose:** Embeddable React/Vue/Svelte component to render `.aia` files in the browser
- **Dependencies:** `@aia/parser` (for parsing), optional WASM backend for heavy lifting
- **API:** `<AIAViewer src={aiaSource} />` or `renderAIA(container, source)`
- **Use case:** Documentation sites, CMS previews, standalone web playground

## Directory Structure (in main repo)

```
packages/
  parser/
    package.json      → @aia/parser
    src/
    tsconfig.json
  viewer/
    package.json      → @aia/viewer
    src/
    tsconfig.json
```

## Publication Steps

1. **Version alignment:** Bump `package.json` version to match the Rust crate release (e.g., `0.1.0`).
2. **Build:**
   ```bash
   cd packages/parser && npm run build
   cd ../viewer && npm run build
   ```
3. **Test:**
   ```bash
   npm test
   ```
4. **Publish:**
   ```bash
   cd packages/parser && npm publish --access public
   cd ../viewer && npm publish --access public
   ```

## Versioning Policy

- `@aia/parser` and `@aia/viewer` versions are **locked** to the corresponding `aia-core` Rust crate version.
- A change in `aia-core` that affects the format spec → bump all JS packages in lockstep.
- Use npm workspaces or independent changesets depending on coupling.

## CI — GitHub Actions

```yaml
name: Publish npm Packages
on:
  release:
    types: [published]
jobs:
  publish:
    runs-on: ubuntu-latest
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-node@v4
        with:
          node-version: 20
          registry-url: https://registry.npmjs.org
      - run: npm ci
      - run: npm run build --workspaces
      - run: npm test --workspaces
      - run: npm publish --workspaces --access public
        env:
          NODE_AUTH_TOKEN: ${{ secrets.NPM_TOKEN }}
```

## Notes

- `@aia/viewer` should tree-shake `@aia/parser` correctly — ensure both are ESM-first with proper `exports` maps.
- Consider a UMD / IIFE build for the viewer for CDN usage (`unpkg.com/@aia/viewer`).
