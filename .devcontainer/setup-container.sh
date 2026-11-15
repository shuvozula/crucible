#!/bin/bash

# Setup script for crucible devcontainer
echo "Setting up Crucible development environment..."

# Install rustup and set up the toolchain
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
export PATH="$HOME/.cargo/bin:$PATH"

# Install rust-src component
rustup component add rust-src

echo "Setup complete! You can now run 'cargo build' in the backend directory."

# Install bash-it if not already installed
if [ ! -d "$HOME/.bash-it" ]; then
    echo "Installing bash-it framework..."
    git clone --depth=1 https://github.com/Bash-it/bash-it.git "$HOME/.bash-it"
    cd "$HOME/.bash-it"
    ./install.sh --silent
fi

# Ensure bash-it is sourced in .bashrc for future sessions
if ! grep -q "bash_it.sh" "$HOME/.bashrc"; then
    echo "source $HOME/.bash-it/bash_it.sh" >> "$HOME/.bashrc"
fi

echo "Bash-it is now configured and ready to use!"
