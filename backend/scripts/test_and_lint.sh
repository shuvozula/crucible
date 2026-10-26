#!/bin/bash

# Test and lint script for Crucible backend

echo "Running Rust linting and tests..."

# Check if we're in the right directory
if [ ! -f "Cargo.toml" ]; then
    echo "Error: This script must be run from the backend directory"
    exit 1
fi

echo "1. Checking code formatting with rustfmt..."
cargo fmt --check || { echo "Formatting issues found! Run 'cargo fmt' to fix."; exit 1; }

echo "2. Running clippy linter..."
cargo clippy --quiet || { echo "Clippy found issues!"; exit 1; }

echo "3. Running integration tests..."
cargo test --quiet || { echo "Tests failed!"; exit 1; }

echo "4. Checking compilation..."
cargo build --quiet || { echo "Compilation failed!"; exit 1; }

echo "✅ All checks passed successfully!"