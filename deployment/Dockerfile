# Multi-stage build for Crucible - Backend and Frontend with Alpine

# Build stage for backend (Rust with Alpine)
FROM rust:1.70-alpine as backend-builder

# Install build dependencies for Rust
RUN apk add --no-cache musl-dev openssl-dev

WORKDIR /app
COPY ./backend .

# Build the Rust application
RUN cargo build --release

# Build stage for frontend (Node.js with Alpine)
FROM node:18-alpine as frontend-builder

WORKDIR /app
# Copy package files first for better caching
COPY ./frontend/package*.json ./
RUN npm ci --only=production

# Copy all frontend source files
COPY ./frontend .

# Build the React application
RUN npm run build

# Final stage - combines both backend and frontend in one image
FROM alpine:latest

# Install ca-certificates for HTTPS connections
RUN apk --no-cache add ca-certificates

# Create non-root user with different uid to avoid conflicts
RUN adduser -D -u 1001 nodejs
RUN adduser -D -u 1002 crucible

WORKDIR /home/crucible

# Copy the built backend binary from builder stage
COPY --from=backend-builder /app/target/release/crucible-backend .

# Copy the built frontend files from builder stage
COPY --from=frontend-builder /app/build ./frontend-build

# Expose ports (backend API and frontend dev server)
EXPOSE 8080 3000

# Set environment variables
ENV PORT=8080
ENV NODE_ENV=production
ENV RUST_LOG=info

# Use a non-root user
USER crucible

# Default command - run the backend server
CMD ["./crucible-backend"]