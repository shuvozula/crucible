# Crucible Manufacturing Execution System

This is a manufacturing execution system backend built with Rust using the Actix Web framework.

## Project Structure

```
.
├── .devcontainer/          # Dev container configuration with predictable naming
│   ├── devcontainer.json   # VS Code devcontainer configuration
│   ├── Dockerfile          # Docker image definition
│   ├── docker-compose.yml  # Docker Compose for predictable container names
│   └── README.md           # Dev container documentation
├── backend/                # Rust backend application
│   ├── src/                # Source code
│   ├── tests/              # Integration tests
│   ├── Cargo.toml          # Cargo manifest
│   ├── .rustfmt.toml       # Rust formatting configuration
│   └── clippy.toml         # Clippy linting configuration
├── frontend/               # Frontend application (React)
├── deployment/             # Deployment configurations
└── docs/                   # Project documentation
```

## Development Environment

### Dev Container Setup

This project uses VS Code devcontainers with predictable container naming:

1. Open the project in VS Code
2. When prompted, reopen in container
3. The container will be named `crucible-dev-container` automatically

### Predictable Container Names

The development environment is configured to use predictable container names through:
- Docker Compose configuration in `.devcontainer/docker-compose.yml`
- Fixed container name `crucible-dev-container` 
- VS Code devcontainer integration with `runArgs`

### Features

- **Rust Backend**: Built with Actix Web framework
- **JSON API Endpoints**: Consistent JSON response format
- **Comprehensive Testing**: Integration tests for all endpoints
- **Code Quality Tools**: rustfmt and clippy integrated
- **Dev Container**: Pre-configured development environment

### Running the Development Environment

```bash
# Using VS Code:
# - Open project in VS Code
# - Reopen in container when prompted

# Using Docker Compose directly:
cd .devcontainer
docker-compose up -d
```

## API Endpoints

- `GET /health` - Health check endpoint returning JSON
- `GET /` - Root endpoint returning JSON

## Testing

Integration tests are included in the `backend/tests/` directory. Run tests with:

```bash
cd backend
cargo test
```

## Code Quality

The project includes:
- **rustfmt**: Automatic code formatting (stable features only)
- **clippy**: Linting and code quality checks
- All tools properly configured in devcontainer

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Ensure all tests pass
5. Submit a pull request