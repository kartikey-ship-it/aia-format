# Example 01: Hello World

A minimal single-file .aia document demonstrating the simplest possible workflow.

## Files

- `index.html` — Single-page HTML document with inline CSS
- `images/` — Placeholder directory for screenshots (add `screenshot.png` when documenting)

## How it was packed

```bash
aia pack --html index.html \
  --title "Hello AIA" \
  --author "AIA Team" \
  -o hello-world.aia
```

## What this shows

- The simplest pack command with a single HTML asset
- Inline CSS within the HTML file
- Metadata (title, author) embedded in the .aia header

## Viewing the result

```bash
aia inspect hello-world.aia
```
