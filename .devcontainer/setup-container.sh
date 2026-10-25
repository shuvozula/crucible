#!/bin/bash

# Setup script for crucible devcontainer
echo "Setting up Crucible development environment..."

# Install oh-my-zsh
sh -c "$(curl -fsSL https://raw.githubusercontent.com/ohmyzsh/ohmyzsh/master/tools/install.sh)" "" --unattended

# Install rustup and set up the toolchain
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
export PATH="$HOME/.cargo/bin:$PATH"

# Install rust-src component
rustup component add rust-src

echo "Setup complete! You can now run 'cargo build' in the backend directory."