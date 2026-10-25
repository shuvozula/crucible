# Crucible Backend

Rust-based backend for the Crucible Manufacturing Execution System.

## Getting Started

1. Install dependencies:
```bash
cargo build
```

2. Run development server:
```bash
cargo run
```

3. Run tests:
```bash
cargo test
```

## Project Structure

- `src/main.rs` - Entry point and application setup
- `src/api/` - API route handlers and controllers
- `src/models/` - Data models and structures
- `src/services/` - Business logic and service implementations
- `src/utils/` - Utility functions and helpers

## API Endpoints

- `GET /api/health` - Health check endpoint
- `GET /api/production` - Production data
- `GET /api/quality` - Quality control data
- `GET /api/maintenance` - Maintenance scheduling data

## Features

- Real-time manufacturing data processing
- Predictive maintenance analytics
- Quality control monitoring
- Production scheduling optimization
- Modular architecture for easy extensibility