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
    zsh \
    sqlite-dev \
    pkgconfig \
    openssl-dev \
    libffi-dev \
    musl-dev \
    gcc \
    g++ \
    make

# Install oh-my-zsh
RUN sh -c "$(curl -fsSL https://raw.githubusercontent.com/ohmyzsh/ohmyzsh/master/tools/install.sh)" "" --unattended

# Install rustfmt and clippy components
RUN rustup component add rustfmt clippy

# Set up working directory
WORKDIR /workspace

# Create developer user
RUN adduser -D -u 1001 developer
USER developer
ENV USER=developer
ENV HOME=/home/developer
ENV PATH="/home/developer/.cargo/bin:$PATH"

# Set the default shell to zsh
SHELL ["/bin/zsh", "-c"]

EXPOSE 8080

CMD ["/bin/zsh"]