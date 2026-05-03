# Docker Distribution

## Dockerfile

```dockerfile
# syntax=docker/dockerfile:1
FROM rust:1.75-slim-bookworm AS builder

WORKDIR /usr/src/aia
COPY aia-core/ ./aia-core/
COPY aia-cli/ ./aia-cli/
COPY Cargo.toml Cargo.lock ./
RUN cargo build --release --manifest-path aia-cli/Cargo.toml

# ---

FROM node:20-slim-bookworm

# Install Puppeteer dependencies for headless Chromium
RUN apt-get update && apt-get install -y \
    chromium \
    fonts-liberation \
    libappindicator3-1 \
    libasound2 \
    libatk-bridge2.0-0 \
    libatk1.0-0 \
    libc6 \
    libcairo2 \
    libcups2 \
    libdbus-1-3 \
    libexpat1 \
    libfontconfig1 \
    libgbm1 \
    libgcc1 \
    libglib2.0-0 \
    libgtk-3-0 \
    libnspr4 \
    libnss3 \
    libpango-1.0-0 \
    libpangocairo-1.0-0 \
    libstdc++6 \
    libx11-6 \
    libx11-xcb1 \
    libxcb1 \
    libxcomposite1 \
    libxcursor1 \
    libxdamage1 \
    libxext6 \
    libxfixes3 \
    libxi6 \
    libxrandr2 \
    libxrender1 \
    libxss1 \
    libxtst6 \
    lsb-release \
    wget \
    xdg-utils \
    && rm -rf /var/lib/apt/lists/*

# Puppeteer environment
ENV PUPPETEER_SKIP_CHROMIUM_DOWNLOAD=true
ENV PUPPETEER_EXECUTABLE_PATH=/usr/bin/chromium

# Install Puppeteer globally
RUN npm install -g puppeteer

# Copy Rust binary from builder
COPY --from=builder /usr/src/aia/target/release/aia /usr/local/bin/aia
RUN chmod +x /usr/local/bin/aia

WORKDIR /work

ENTRYPOINT ["aia"]
```

## Build

```bash
docker build -t ghcr.io/yourorg/aia-toolchain:latest .
```

## Usage

### HTML to AIA

```bash
docker run -v $(pwd):/work ghcr.io/yourorg/aia-toolchain:latest \
  aia build --html /work/report.html --output /work/report.aia
```

### PDF to AIA

```bash
docker run -v $(pwd):/work ghcr.io/yourorg/aia-toolchain:latest \
  aia build --pdf /work/report.pdf --output /work/report.aia
```

### Headless HTML → PDF → AIA Pipeline

For converting raw HTML to AIA (rendering PDF via Puppeteer internally):

```bash
docker run -v $(pwd):/work ghcr.io/yourorg/aia-toolchain:latest \
  aia build --html /work/report.html --render-pdf --output /work/report.aia
```

## Publish to GitHub Container Registry

### 1. Login

```bash
echo $GHCR_PAT | docker login ghcr.io -u yourorg --password-stdin
```

### 2. Tag and Push

```bash
docker tag ghcr.io/yourorg/aia-toolchain:latest ghcr.io/yourorg/aia-toolchain:0.1.0
docker push ghcr.io/yourorg/aia-toolchain:latest
docker push ghcr.io/yourorg/aia-toolchain:0.1.0
```

### 3. GitHub Actions Automation

`.github/workflows/publish-docker.yml`:

```yaml
name: Publish Docker Image
on:
  release:
    types: [published]
jobs:
  docker:
    runs-on: ubuntu-latest
    permissions:
      contents: read
      packages: write
    steps:
      - uses: actions/checkout@v4

      - name: Set up QEMU
        uses: docker/setup-qemu-action@v3

      - name: Set up Docker Buildx
        uses: docker/setup-buildx-action@v3

      - name: Login to GHCR
        uses: docker/login-action@v3
        with:
          registry: ghcr.io
          username: ${{ github.actor }}
          password: ${{ secrets.GITHUB_TOKEN }}

      - name: Extract metadata
        id: meta
        uses: docker/metadata-action@v5
        with:
          images: ghcr.io/${{ github.repository }}/aia-toolchain
          tags: |
            type=semver,pattern={{version}}
            type=semver,pattern={{major}}.{{minor}}
            type=raw,value=latest,enable={{is_default_branch}}

      - name: Build and push
        uses: docker/build-push-action@v5
        with:
          context: .
          push: true
          tags: ${{ steps.meta.outputs.tags }}
          labels: ${{ steps.meta.outputs.labels }}
          platforms: linux/amd64,linux/arm64
          cache-from: type=gha
          cache-to: type=gha,mode=max
```

## Multi-Platform Notes

The Dockerfile uses Rust \+ Node on Debian Bookworm. Puppeteer with system Chromium works well on `linux/amd64` and `linux/arm64`.

If you need additional platforms, ensure the `rust:1.75-slim-bookworm` base image supports them.
