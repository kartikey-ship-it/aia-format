# Example 02: Chart Demo

An interactive .aia document with multiple assets: HTML, CSS, and JavaScript.

## Files

- `index.html` — Page structure and canvas element
- `style.css` — External styles for layout, typography, and colors
- `app.js` — Vanilla JS to draw a bar chart on the HTML `<canvas>`
- `images/` — Placeholder directory for screenshots (add `screenshot.png` when documenting)

## How it was packed

```bash
aia pack --html index.html \
  --css style.css \
  --js app.js \
  --title "Revenue Chart Demo" \
  --author "AIA Team" \
  -o chart-demo.aia
```

## What this shows

- Multi-asset pipeline: HTML, CSS, and JS bundled into a single .aia
- Canvas-based data visualization
- Responsive layout with external CSS
- HiDPI (Retina) canvas scaling

## Viewing the result

```bash
aia inspect chart-demo.aia
```
