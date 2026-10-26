# Crucible Manufacturing Execution System

A full-stack manufacturing execution system with Rust backend and React frontend.

## Project Structure

```
crucible/
├── backend/          # Rust backend API
│   ├── src/          # Source code
│   ├── tests/        # Integration tests
│   ├── .rustfmt.toml # Formatting configuration
│   └── Cargo.toml    # Dependencies
├── frontend/         # React frontend
│   ├── src/          # Source code
│   └── package.json  # Frontend dependencies
├── deployment/       # Kubernetes manifests
├── Dockerfile        # Multi-stage build for backend and frontend
└── .devcontainer.json # Development container configuration
```

## Development Setup

### Using Dev Container (Recommended)

1. Install the Dev Containers extension in VS Code
2. Open the project folder in VS Code
3. Run "Dev Containers: Reopen in Container"
4. The container will automatically set up:
   - Rust 1.89 toolchain
   - Node.js environment
   - All necessary development tools
   - Proper workspace mounting

### Manual Setup

1. Install Rust: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
2. Install Node.js and npm
3. Navigate to backend directory and run `cargo build`

## Building the Application

### Build Docker Image
```bash
docker build -t crucible-app .
```

### Build Backend Only
```bash
cd backend
cargo build --release
```

### Build Frontend Only
```bash
cd frontend
npm install
npm run build
```

## Testing

The backend includes integration tests using Actix Web's test framework:

### Running Tests
```bash
cd backend
cargo test
```

### Test Structure
- Integration tests in `tests/integration_test.rs`
- Comprehensive endpoint testing for all API routes
- JSON response validation for all endpoints

## Linting and Formatting

The project includes linting configuration to ensure code quality:

### Available Tools
- **Clippy**: Rust's linter for catching common mistakes
- **rustfmt**: Code formatter for consistent style

### Running Linters
```bash
# Run clippy linter
cd backend
cargo clippy

# Format code with rustfmt
cd backend
cargo fmt
```

## Deployment

### Kubernetes (using Kustomize)
```bash
kubectl apply -k deployment/overlays/dev
```

## API Endpoints

- `/health` - Health check endpoint (returns JSON)
- `/production` - Production data endpoints
- `/quality` - Quality inspection endpoints  
- `/maintenance` - Maintenance scheduling endpoints

## Features

- Modular backend architecture with proper separation of concerns
- Full Kubernetes deployment configuration with Kustomize
- Multi-stage Docker build process that combines both components
- Development container for consistent environment across team members
- Proper error handling, logging, and database connectivity support
- All API responses return JSON format