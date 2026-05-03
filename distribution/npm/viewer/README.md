# @aia/viewer

Embeddable AIA viewer for the browser. Renders `.aia` files inside a sandboxed iframe with asset blob injection.

## Install

```bash
npm install @aia/viewer
```

## Quick Start

### From a File input

```html
<div id="viewer" style="width:100%;height:600px;"></div>
<input type="file" id="file-input" accept=".aia" />
```

```typescript
import { renderAiaViewer } from '@aia/viewer';

const container = document.getElementById('viewer')!;
const input = document.getElementById('file-input') as HTMLInputElement;

input.addEventListener('change', async (e) => {
  const file = (e.target as HTMLInputElement).files?.[0];
  if (file) await renderAiaViewer(container, file);
});
```

### From raw bytes

```typescript
import { renderAiaViewerFromData } from '@aia/viewer';

const response = await fetch('/document.aia');
const data = new Uint8Array(await response.arrayBuffer());

renderAiaViewerFromData(container, data, {
  hideHeader: false,
  sandbox: 'allow-scripts allow-same-origin',
});
```

## API

### `renderAiaViewer(container: HTMLElement, file: File, opts?: ViewerOptions): Promise<void>`

Reads a `File`, parses it, and renders the interactive content into `container`.

### `renderAiaViewerFromData(container: HTMLElement, data: Uint8Array, opts?: ViewerOptions): void`

Renders directly from raw bytes (synchronous after parse).

### `ViewerOptions`

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `hideHeader` | `boolean` | `false` | Hide the floating title/author bar |
| `sandbox` | `string` | `allow-scripts allow-same-origin` | iframe sandbox attribute tokens |
| `containerStyles` | `string` | `position:relative;…` | Inline CSS for the container |

## How it works

1. Uses `@aia/parser` to extract the WebBundle
2. Creates `Blob` URLs for each asset (CSS, JS, images, WASM)
3. Replaces asset paths in the index HTML with blob URLs
4. Injects the result into a sandboxed `<iframe>`
5. Cleans up blob URLs when the iframe is removed from the DOM

## Styling

The container is given a dark background (`#0a0a0a`) by default. Override via `containerStyles`:

```typescript
renderAiaViewerFromData(container, data, {
  containerStyles: 'width:100%;height:100vh;background:#fff;',
});
```

## Build

```bash
npm install
tsc
```
