# syntax=docker/dockerfile:1

# =============================================================================
# Stage 1 — Builder: compile aia-cli from source
# =============================================================================
FROM rust:1.82-slim AS builder

WORKDIR /usr/src/aia

# Copy the full workspace so Cargo can resolve all members
COPY . .

# Build only the CLI crate (aia-core is a workspace dependency)
RUN cargo build --release -p aia-cli

# =============================================================================
# Stage 2 — Runtime: Node.js 20 + Chromium + aia binary
# =============================================================================
FROM node:20-slim

# Install Puppeteer system dependencies for headless Chromium
RUN apt-get update && apt-get install -y --no-install-recommends \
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
    libgcc-s1 \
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
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Puppeteer environment — use system Chromium, do not download again
ENV PUPPETEER_SKIP_CHROMIUM_DOWNLOAD=true
ENV PUPPETEER_EXECUTABLE_PATH=/usr/bin/chromium

# Install Puppeteer globally (needed by html2pdf.mjs)
RUN npm install -g puppeteer

# Copy the built aia binary
COPY --from=builder /usr/src/aia/target/release/aia /usr/local/bin/aia
RUN chmod +x /usr/local/bin/aia

# Copy html2pdf tool and aia-build script
COPY --from=builder /usr/src/aia/tools/html2pdf.mjs /usr/local/share/aia/tools/html2pdf.mjs
COPY --from=builder /usr/src/aia/bin/aia-build /usr/local/bin/aia-build

# Patch aia-build for container paths
RUN sed -i 's|AIA_ROOT="$(cd "$(dirname "$0")/.." && pwd)"|AIA_ROOT="/usr/local/share/aia"|' /usr/local/bin/aia-build && \
    sed -i 's|AIA_CLI="$AIA_ROOT/target/release/aia"|AIA_CLI="/usr/local/bin/aia"|' /usr/local/bin/aia-build && \
    chmod +x /usr/local/bin/aia-build

WORKDIR /work

ENTRYPOINT ["aia"]
CMD ["--help"]
