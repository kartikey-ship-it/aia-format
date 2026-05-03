#!/bin/bash
set -e

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"

docker build -t aia-format/toolchain:latest \
  -f "$SCRIPT_DIR/Dockerfile" \
  "$SCRIPT_DIR/../../aia"

docker tag aia-format/toolchain:latest ghcr.io/kartikey-ship-it/aia-toolchain:v1.0.0

echo "Tagged: aia-format/toolchain:latest"
echo "Tagged: ghcr.io/kartikey-ship-it/aia-toolchain:v1.0.0"
