#!/bin/bash
set -e

# Setup script for crucible devcontainer
echo "Setting up Crucible development environment..."

export CARGO_HOME="$HOME/.cargo"
export RUSTUP_HOME="$HOME/.rustup"
export PATH="$CARGO_HOME/bin:$PATH"

# Install rustup and set up the toolchain in developer's home directory
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --no-modify-path

# Install components (including llvm-tools-preview for code coverage)
rustup component add rust-src rustfmt clippy rust-analyzer llvm-tools-preview

# Install cargo-llvm-cov for test coverage
cargo install cargo-llvm-cov

# Configure global Cargo aliases for coverage. The regex is deliberately
# unquoted: cargo splits an alias on whitespace without stripping quotes, so
# '(tests/|migration/)' reaches llvm-cov literally and matches no file.
mkdir -p "$CARGO_HOME"
cat << 'EOF' > "$CARGO_HOME/config.toml"
[alias]
cov = "llvm-cov --ignore-filename-regex (tests/|migration/)"
cov-html = "llvm-cov --ignore-filename-regex (tests/|migration/) --html"
cov-lcov = "llvm-cov --ignore-filename-regex (tests/|migration/) --lcov --output-path lcov.info"
EOF

# Ensure CARGO_HOME, RUSTUP_HOME, and PATH persist in interactive shells
if ! grep -q "CARGO_HOME" "$HOME/.bashrc"; then
    cat << 'EOF' >> "$HOME/.bashrc"
export CARGO_HOME="$HOME/.cargo"
export RUSTUP_HOME="$HOME/.rustup"
export PATH="$CARGO_HOME/bin:$PATH"
EOF
fi

echo "Setup complete! You can now run 'cargo build' and 'cargo cov' in the backend directory."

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
