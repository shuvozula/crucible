# Simple, stable devcontainer for Crucible
FROM rust:1.89-alpine

# Install comprehensive development dependencies including all necessary build tools and libraries
RUN apk add --no-cache \
    curl \
    wget \
    gnupg \
    build-base \
    git \
    nodejs \
    npm \
    bash \
    sqlite-dev \
    pkgconfig \
    openssl-dev \
    libffi-dev \
    musl-dev \
    gcc \
    g++ \
    make

# Install rustfmt and clippy components
RUN rustup component add rustfmt clippy

# Set up user and proper home directory permissions for developer user FIRST
RUN adduser -D developer && \
    mkdir -p /home/developer/.cargo && \
    chown -R developer:developer /home/developer/.cargo && \
    chmod -R 755 /home/developer/.cargo

# Set up working directory
WORKDIR /workspace

# Run setup-container.sh during build to ensure proper initialization
COPY setup-container.sh /tmp/setup-container.sh
RUN chmod +x /tmp/setup-container.sh && \
    su - developer -c "/tmp/setup-container.sh"

# Set the default shell to bash
SHELL ["/bin/bash", "-c"]

EXPOSE 8080

CMD ["/bin/bash"]
