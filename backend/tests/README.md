# Backend Tests

This directory contains integration tests for the Crucible backend API.

## Running Tests

```bash
cd backend
cargo test
```

## Test Structure

- `integration_test.rs` - Comprehensive endpoint testing for all API routes
- Tests verify JSON response format and endpoint behavior
- Integration testing using Actix Web's built-in test utilities

## Testing Coverage

- Health check endpoint (`/health`) 
- Root endpoint (`/`)
- JSON response validation for all endpoints
- Error handling scenarios