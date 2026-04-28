# syntax=docker/dockerfile:1.6

# ---------- Builder ----------
FROM rust:1.85-alpine AS builder

RUN apk add --no-cache musl-dev

WORKDIR /build

# Cache deps layer: copy manifests first.
COPY Cargo.toml Cargo.lock* ./
RUN mkdir -p src && echo 'fn main(){}' > src/main.rs \
 && cargo build --release \
 && rm -rf src

# Real source.
COPY src ./src
COPY tests ./tests

# Touch main so cargo rebuilds with the real code.
RUN touch src/main.rs && cargo build --release && cargo test --release

# ---------- Runtime ----------
FROM alpine:3.20

RUN adduser -D -u 1000 wt
WORKDIR /work
USER wt

COPY --from=builder /build/target/release/whentime /usr/local/bin/whentime

ENTRYPOINT ["/usr/local/bin/whentime"]
CMD ["--help"]
