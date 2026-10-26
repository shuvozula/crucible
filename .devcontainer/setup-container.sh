#!/bin/bash

# Setup script for crucible devcontainer
echo "Setting up Crucible development environment..."

# Install rustup and set up the toolchain
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
export PATH="$HOME/.cargo/bin:$PATH"

# Install rust-src component
rustup component add rust-src

echo "Setup complete! You can now run 'cargo build' in the backend directory."