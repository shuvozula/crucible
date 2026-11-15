# Ubuntu-based devcontainer for Crucible
# Uses Ubuntu to support docker-outside-of-docker (requires apt-get)
FROM rust:1.99-bookworm

# Install comprehensive development dependencies
RUN apt-get update && apt-get install -y --no-install-recommends \
    curl \
    wget \
    gnupg \
    build-essential \
    git \
    nodejs \
    npm \
    bash \
    libsqlite3-dev \
    pkg-config \
    libssl-dev \
    libffi-dev \
    ca-certificates \
    apt-transport-https \
    lsb-release \
    && rm -rf /var/lib/apt/lists/*

# Install Docker CE client for docker-outside-of-docker
RUN curl -fsSL https://download.docker.com/linux/debian/gpg | gpg --dearmor -o /usr/share/keyrings/docker-archive-keyring.gpg && \
    echo "deb [arch=$(dpkg --print-architecture) signed-by=/usr/share/keyrings/docker-archive-keyring.gpg] https://download.docker.com/linux/debian $(lsb_release -cs) stable" > /etc/apt/sources.list.d/docker.list && \
    apt-get update && apt-get install -y --no-install-recommends docker-ce-cli && \
    rm -rf /var/lib/apt/lists/*

# Install rustfmt, clippy, and rust-src components
RUN rustup component add rustfmt clippy rust-src rust-analyzer llvm-tools-preview && \
    cargo install cargo-llvm-cov

# Set up developer user and proper home directory permissions
RUN useradd -m -s /bin/bash developer && \
    mkdir -p /home/developer/.cargo && \
    chown -R developer:developer /home/developer/.cargo && \
    chmod -R 755 /home/developer/.cargo
# Add the developer user to the docker group and daemon group so it can read/write the socket
RUN usermod -aG daemon developer

# Set up working directory
WORKDIR /workspace

# Run setup-container.sh during build to ensure proper initialization
COPY setup-container.sh /tmp/setup-container.sh
RUN chmod +x /tmp/setup-container.sh && \
    su - developer -c "/tmp/setup-container.sh"

RUN rustup component add rust-analyzer

# Set the default shell to bash
SHELL ["/bin/bash", "-c"]

EXPOSE 8080

CMD ["/bin/bash"]
