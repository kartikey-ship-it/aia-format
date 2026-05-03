# AIA Docker Distribution

Headless container for the AIA toolchain: HTML → PDF → `.AIA`.

## Build

```bash
./build.sh
```

Or manually:

```bash
docker build -t aia-format/toolchain:latest -f Dockerfile ../../aia
```

## Usage

### `aia` CLI (default entrypoint)

Show help:

```bash
docker run --rm aia-format/toolchain:latest
```

Pack an HTML file into `.AIA` (mount current directory to `/work`):

```bash
docker run --rm -v "$(pwd):/work" aia-format/toolchain:latest \
  pack --html /work/index.html --title "My Report" --author "You" -o /work/out.aia
```

Inspect a `.AIA` file:

```bash
docker run --rm -v "$(pwd):/work" aia-format/toolchain:latest \
  inspect /work/document.aia
```

Verify signatures:

```bash
docker run --rm -v "$(pwd):/work" aia-format/toolchain:latest \
  verify /work/document.aia
```

Extract contents:

```bash
docker run --rm -v "$(pwd):/work" aia-format/toolchain:latest \
  extract /work/document.aia -o /work/extracted/
```

### `aia-build` (HTML → PDF → .AIA pipeline)

Override the entrypoint to use the one-command pipeline:

```bash
docker run --rm -v "$(pwd):/work" --entrypoint aia-build \
  aia-format/toolchain:latest \
  --html /work/index.html --title "My Report" --author "You" -o /work/out.aia
```

## Docker Compose

A `docker-compose.yml` is provided for local testing.

```bash
cd distribution/docker
docker compose run --rm aia pack --html /work/index.html -o /work/out.aia
```

Or use the `aia-build` service:

```bash
docker compose run --rm aia-build --html /work/index.html --title "My Report" -o /work/out.aia
```

## Image Details

| Property | Value |
|---|---|
| Base (runtime) | `node:20-slim` (Debian Bookworm) |
| Base (builder) | `rust:1.82-slim` |
| Chromium | System package (via `apt`) |
| Puppeteer | Installed globally, skips Chromium download |
| Binary | `aia` (Rust CLI) |
| Script | `aia-build` (Bash pipeline) |
| Workdir | `/work` |
