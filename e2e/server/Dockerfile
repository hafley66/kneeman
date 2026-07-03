# CI-TARGETED. NOT runnable on this dev machine: there is no docker on this mac and this task did
# not attempt to install one. Authored against the documented contract only; verify it in an actual
# CI runner before relying on it.
#
# Builds the smash-signaling relay from source (small axum crate, no wasm/emsdk toolchain needed)
# and serves it standalone. build/web/ (the Godot wasm export) is NOT built here: the CI job builds
# it on the host runner (the emsdk/Godot toolchain stays off this image, same split as the mac dev
# flow) and bind-mounts it in at runtime as a read-only volume, see compose.yaml.

FROM rust:1-slim-bookworm AS build
WORKDIR /src
# openssl(vendored, pulled in by web-push) needs a C compiler + perl at build time.
RUN apt-get update && apt-get install -y --no-install-recommends build-essential perl pkg-config \
    && rm -rf /var/lib/apt/lists/*
COPY signaling/ ./signaling/
WORKDIR /src/signaling
RUN cargo build --release -p smash-signaling

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*
COPY --from=build /src/signaling/target/release/smash-signaling /usr/local/bin/smash-signaling

# Defaults for the container; compose.yaml overrides GAME_DIR to the mounted build/web volume.
ENV BIND_ADDR=0.0.0.0:3537
ENV GAME_DIR=/srv/game
ENV EV_LOG_PATH=/var/log/smash/ev.log

EXPOSE 3537
ENTRYPOINT ["/usr/local/bin/smash-signaling"]
