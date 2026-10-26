# Crucible Development Container

## Overview

This repository contains the devcontainer configuration for Crucible development. The setup has been optimized to work reliably with VS Code and avoid permission issues that were occurring with automatic feature installation.

## Key Changes Made

1. **Switched to Alpine base image** (`rust:1.89-alpine`) for better compatibility
2. **Used developer user instead of root** to maintain proper permissions
3. **Removed problematic DooD features** that were causing permission errors
4. **Added Docker socket mounting** for host Docker access without requiring DooD
5. **Configured bash shell** to avoid zsh colorization issues

## Configuration Files

### .devcontainer/Dockerfile
- Uses Alpine Linux base image
- Installs all necessary development dependencies
- Creates developer user with proper permissions
- Sets bash as default shell

### .devcontainer/docker-compose.yml
- Uses network_mode: host for direct port access
- Mounts Docker socket for host Docker access
- Sets proper user permissions
- Exposes necessary ports (8080, 3000)

### .devcontainer/devcontainer.json
- Configures VS Code devcontainer settings
- Enables proper extension support
- Disables docker credential helper to avoid conflicts

## Usage

1. Open this project in VS Code
2. VS Code will automatically detect and use the devcontainer configuration
3. The container will start with all necessary dependencies pre-installed

## Troubleshooting

If you encounter issues:
1. Ensure Docker Desktop is running
2. Verify that VS Code has devcontainer extension installed
3. Check that your user has proper permissions to access Docker socket
4. If problems persist, try rebuilding the container: `Ctrl+Shift+P` → "Dev Containers: Rebuild Container"

## Features

- Full Rust development environment with rustfmt and clippy
- Node.js and npm for frontend development
- Git and SSH support
- All necessary build tools and libraries
- Direct access to host Docker daemon