#!/usr/bin/env bash
set -eux

# This script builds Windows artifacts (on Windows or using a cross toolchain)
# and copies them into repo-relative dist/ directory.

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

mkdir -p dist

# Build payload and injector for Windows (adjust targets if needed)
if command -v rustup >/dev/null 2>&1; then
  rustup target add x86_64-pc-windows-gnu || true
fi

cargo build -p payload --release --target x86_64-pc-windows-gnu || true
cargo build -p injector --release --target x86_64-pc-windows-gnu || true

# Build Java
if [ -d java ]; then
  (cd java && mvn -T 1C package -DskipTests) || true
fi

# Copy artifacts
cp -v target/*/release/*.{dll,lib,exe} dist/ || true
cp -v target/release/*.{dll,lib,exe} dist/ || true
cp -v java/target/*-launcher-*.jar dist/ || true

ls -la dist
