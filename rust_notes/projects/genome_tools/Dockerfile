# Multi-stage build: compile in a full Rust image, ship only the binary.

# ---- build stage ----
FROM rust:1-slim AS build
WORKDIR /src
# Copy the manifests first and build the dependencies, so Docker caches them
# and later code changes don't recompile every crate.
COPY Cargo.toml Cargo.lock ./
COPY crates/kmer-core/Cargo.toml crates/kmer-core/
COPY crates/kmer-cli/Cargo.toml crates/kmer-cli/
RUN mkdir -p crates/kmer-core/src crates/kmer-core/benches crates/kmer-cli/src \
 && echo "" > crates/kmer-core/src/lib.rs \
 && echo "fn main() {}" > crates/kmer-core/benches/kmers.rs \
 && echo "fn main() {}" > crates/kmer-cli/src/main.rs \
 && cargo build --release -p kmer-cli \
 && rm -rf crates/*/src
# Now the real source.
COPY crates crates
RUN touch crates/kmer-core/src/lib.rs crates/kmer-cli/src/main.rs \
 && cargo build --release -p kmer-cli

# ---- runtime stage ----
FROM debian:bookworm-slim
# run as an unprivileged user, never as root
RUN useradd --system --uid 10001 app
USER app
COPY --from=build /src/target/release/kmers /usr/local/bin/kmers
ENTRYPOINT ["kmers"]
