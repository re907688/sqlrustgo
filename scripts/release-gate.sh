#!/bin/bash
set -e

echo "======================================"
echo "SQLRustGo Release Gate Script"
echo "======================================"

# 1. Check Rust formatting
echo "[1/5] Checking code formatting..."
cargo fmt --check

# 2. Run Clippy lint
echo "[2/5] Running Clippy..."
cargo clippy -- -W clippy::all -D warnings

# 3. Run tests
echo "[3/5] Running tests..."
cargo test

# 4. Check audit
echo "[4/5] Running security audit..."
if command -v cargo-audit &> /dev/null; then
    cargo audit
else
    echo "cargo-audit not installed, skipping..."
fi

# 5. Build release
echo "[5/5] Building release..."
cargo build --release

echo "======================================"
echo "All checks passed! Ready for release."
echo "======================================"
