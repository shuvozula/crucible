# Dev Container Configuration

This directory contains configuration files for the Crucible development environment using devcontainers and Docker Compose.

## Files

- `devcontainer.json`: VS Code devcontainer configuration
- `Dockerfile`: Docker image definition for the development environment
- `docker-compose.yml`: Docker Compose configuration for predictable container naming

## Usage

To use this devcontainer with predictable naming:

1. Open this project in VS Code
2. When prompted, reopen in container
3. The container will be named `crucible-dev-container` automatically

Alternatively, you can use Docker Compose directly:

```bash
docker-compose up -d
```

This ensures consistent container names across development environments.

## Container Name

The container is configured with a fixed name: `crucible-dev-container`

## Troubleshooting

### Build Errors

If you encounter build errors like "can't find crate for `digest`", this typically happens when the system dependencies needed for Rust crypto crates are missing. All necessary dependencies have been included in this Dockerfile.

### Rebuilding the Container

When you make changes to this configuration:
1. Close VS Code completely
2. Reopen the project and select "Reopen in Container" 
3. Or use `Dev Containers: Rebuild Container` command from Command Palette

The container will automatically have all necessary system libraries for building the Rust backend.