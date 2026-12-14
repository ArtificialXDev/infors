# syntax=docker/dockerfile:1

FROM rust:1.88-slim-bookworm AS builder

RUN apt-get update \
 && apt-get install -y --no-install-recommends pkg-config libx11-dev libxrandr-dev \
 && rm -rf /var/lib/apt/lists/*

WORKDIR /build

# Compile the dependency graph on its own so a source edit does not re-download it.
COPY Cargo.toml Cargo.lock ./
RUN mkdir -p src \
 && printf 'fn main() {}\n' > src/main.rs \
 && cargo build --release --locked \
 && rm -rf src target/release/infors target/release/deps/infors-*

COPY schema.json ./
COPY src ./src
RUN cargo build --release --locked

FROM debian:bookworm-slim AS runtime

LABEL org.opencontainers.image.title="infors" \
      org.opencontainers.image.description="Fast, minimal, customizable system info tool in Rust" \
      org.opencontainers.image.source="https://github.com/Unanimous-Inc/infors" \
      org.opencontainers.image.licenses="MIT"

# libX11/libXrandr are linked at runtime; the rest of what infors reads comes
# from /proc and /etc/os-release, which the container always has.
RUN apt-get update \
 && apt-get install -y --no-install-recommends libx11-6 libxrandr2 \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --uid 10001 --user-group --create-home --home-dir /home/infors infors

COPY --from=builder /build/target/release/infors /usr/local/bin/infors

USER infors
ENV HOME=/home/infors \
    XDG_CONFIG_HOME=/home/infors/.config \
    XDG_CACHE_HOME=/home/infors/.cache

ENTRYPOINT ["infors"]
