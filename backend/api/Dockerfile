# cargo-chef comes preinstalled here. Building it from source made every build that missed
# the layer cache pay for compiling it first.
FROM lukemathwalker/cargo-chef:latest-rust-1.101 AS base

WORKDIR /app

# The tag of the image follows the patch releases of rust. Installing the pinned toolchain before
# anything is compiled makes the dependencies and the binary use the same compiler, a different
# one would compile every dependency again.
COPY rust-toolchain ./
RUN rustup toolchain install --profile minimal

FROM base AS planner

COPY ./backend ./backend
COPY ./shared ./shared
COPY ./tracker/arcadia_tracker ./tracker/arcadia_tracker
# Cargo.lock has to be part of the recipe. Without it cargo re-resolves the dependency graph
# on every build, so the recipe (and with it the whole cooked dependency cache) is invalidated
# as soon as any transitive crate publishes a new version.
COPY Cargo.toml Cargo.lock ./

# Creates the manifest for dependencies
RUN cargo chef prepare --recipe-path recipe.json

FROM base AS builder

COPY --from=planner /app/recipe.json recipe.json
# Deployments build on the host that runs them, so default to its CPU. CI overrides it because
# its build cache is shared between runners with different CPUs.
ARG TARGET_CPU=native
ENV RUSTFLAGS="-C target-cpu=${TARGET_CPU}"
COPY --from=planner /app/backend/api/vendored /app/backend/api/vendored/

# Set to "false" to build without optimizations (faster build though).
ARG PRODUCTION_BUILD=true

# Overrides `lto` of the release profile when set. The CI uses "thin", which links much faster,
# production images keep the value of Cargo.toml.
ARG CARGO_PROFILE_RELEASE_LTO

# Set to "true" to also store the compiled dependencies in a layer. Layer caches, like the one of
# the CI, do not include the cache mounts, so the build below fills an empty target from it.
ARG EXPORT_COOKED_DEPS=false

# Caches the target directory for intermediate build artifacts.
# `cargo chef cook` downloads, builds, and caches all of the dependencies for future builds.
# The cache ids are distinct from the tracker's so the two images can build in parallel instead
# of serializing on a shared `sharing=locked` mount.
RUN --mount=type=cache,id=arcadia-api-target,target=/app/target,sharing=locked \
    --mount=type=cache,id=arcadia-api-cargo-registry,target=/usr/local/cargo/registry,sharing=locked \
    if [ "$PRODUCTION_BUILD" = "true" ]; then \
    cargo chef cook --bin arcadia-api --release --recipe-path recipe.json; \
    else \
    cargo chef cook --bin arcadia-api --recipe-path recipe.json; \
    fi && \
    mkdir /app/cooked && \
    if [ "$EXPORT_COOKED_DEPS" = "true" ]; then cp -a /app/target/. /app/cooked/; fi

# Only the Rust sources. A blanket `COPY . .` also pulled in frontend/, docs/ and media/, so
# editing anything there invalidated the layer below and re-linked the binary for nothing.
COPY Cargo.toml Cargo.lock ./
COPY ./.sqlx ./.sqlx
COPY ./backend ./backend
COPY ./shared ./shared
COPY ./tracker/arcadia_tracker ./tracker/arcadia_tracker
# The plugins of the instance, when it has some: the pattern makes the directory optional, which
# needs another file that always exists.
COPY rust-toolchain plugin[s] ./plugins/

# The finished binary is placed in /usr/local/bin because it can't be conditionally copied from the runtime stage, so
# both prod and dev can be copied from the same place.
# build.rs reads `api.demo_mode` from the configuration to decide whether to embed the demo
# fixtures. It is mounted as a secret so the rest of it does not end up in an image layer.
# With plugins, the binary is the one of their crate. It shares the target directory, so the
# dependencies cooked above are not compiled again.
RUN --mount=type=secret,id=arcadia_config,target=/app/config.yml \
    --mount=type=cache,id=arcadia-api-target,target=/app/target,sharing=locked \
    --mount=type=cache,id=arcadia-api-cargo-registry,target=/usr/local/cargo/registry,sharing=locked \
    if [ -z "$(ls -A /app/target)" ]; then cp -a /app/cooked/. /app/target/; fi && \
    export SQLX_OFFLINE=true CARGO_TARGET_DIR=/app/target && \
    if [ -f plugins/Cargo.toml ]; then \
    cd plugins && { [ -f Cargo.lock ] || cp ../Cargo.lock .; }; \
    fi && \
    if [ "$PRODUCTION_BUILD" = "true" ]; then \
    cargo build --bin arcadia-api --release && mv /app/target/release/arcadia-api /usr/local/bin; \
    else \
    cargo build --bin arcadia-api && mv /app/target/debug/arcadia-api /usr/local/bin; \
    fi

FROM debian:trixie-slim AS runtime

WORKDIR /app

RUN apt-get update && apt-get install -y openssl curl ca-certificates

COPY --from=builder /usr/local/bin/arcadia-api /usr/local/bin

ENTRYPOINT ["/usr/local/bin/arcadia-api"]
