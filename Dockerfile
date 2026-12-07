# syntax=docker/dockerfile:1
# One image with the server, the CLI, the built portal, and Mesa's lavapipe so model thumbnails render
# without a GPU. Build: docker build -t hoard .
# Blender and ffmpeg aren't in the image: switch them on in the portal's Settings and Hoard downloads them into the
# cache volume. The X and GL libraries below are what Blender's official Linux build needs, even run headless.
#
# Layers are ordered so CI's layer cache does the work: the npm install and the compiled Rust dependencies are
# their own layers, rebuilt only when package-lock.json or Cargo.lock/the manifests change, not on every code change.

FROM node:24-slim AS web
WORKDIR /web
COPY web/package.json web/package-lock.json ./
RUN npm ci
COPY web/ ./
# The catalogs, shared with the server (the portal reads them from ../locales).
COPY locales /locales
RUN npm run build

# The compiler (stable, from rust-toolchain.toml) and cargo-chef, which change almost never.
FROM rust:1-slim-trixie AS chef
# A C++ compiler for ymfm, which plays the Yamaha chips in VGM files.
RUN apt-get update && apt-get install -y --no-install-recommends g++ && rm -rf /var/lib/apt/lists/*
WORKDIR /src
COPY rust-toolchain.toml ./
RUN rustup update --no-self-update stable && rustup toolchain install
RUN cargo install cargo-chef --locked --version ^0.1

# The dependency list, from the manifests alone.
FROM chef AS plan
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
# xtask is a workspace member; it isn't built, but cargo needs its manifest to load the workspace.
COPY xtask ./xtask
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS build
# Every dependency, compiled: this layer stays cached until the recipe (Cargo.lock or a manifest) changes.
COPY --from=plan /src/recipe.json ./
RUN cargo chef cook --release --locked --recipe-path recipe.json -p hoardd -p hoard
COPY Cargo.toml Cargo.lock rustfmt.toml clippy.toml ./
COPY crates ./crates
COPY xtask ./xtask
# The server's build checks and embeds the catalogs.
COPY locales ./locales
COPY localization ./localization
COPY tools/unreal_export.py ./tools/unreal_export.py
# The version this build reports, when it isn't Cargo.toml's: CI passes an :edge build's X.Y.Z+edge.<sha>.
ARG HOARD_VERSION=
RUN cargo build --release --locked -p hoardd -p hoard

# Registry client: exports merged OCI layers without a Docker daemon or socket.
FROM golang:1.26 AS crane
RUN CGO_ENABLED=0 GOBIN=/out go install github.com/google/go-containerregistry/cmd/crane@v0.22.1

FROM debian:trixie-slim
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates mesa-vulkan-drivers libvulkan1 fonts-dejavu-core timgm6mb-soundfont \
    tar tini libc-bin libnss3 libasound2t64 libxrandr2 libxcursor1 libxinerama1 libglib2.0-0t64 \
    libx11-6 libxi6 libxxf86vm1 libxfixes3 libxrender1 libxext6 libxkbcommon0 libsm6 libice6 libgl1 libegl1 \
    libdbus-1-3 libatk1.0-0t64 libatk-bridge2.0-0t64 libxcomposite1 libxdamage1 libpango-1.0-0 libcairo2 libatspi2.0-0t64 \
 && rm -rf /var/lib/apt/lists/* \
 && mkdir -p /config /library /cache
# NVIDIA's Vulkan and EGL manifests. The NVIDIA Container Toolkit mounts the driver's libraries but copies these from
# the host, and many hosts (Unraid, headless servers without a Vulkan loader) have none, which leaves the GPU unused.
# With no NVIDIA GPU passed in, the libraries they name aren't there and the loaders skip them.
COPY deploy/nvidia/nvidia_icd.json /usr/share/vulkan/icd.d/nvidia_icd.json
COPY deploy/nvidia/10_nvidia.json /usr/share/glvnd/egl_vendor.d/10_nvidia.json
COPY --from=crane /out/crane /usr/local/bin/crane
COPY --from=crane /go/pkg/mod/github.com/google/go-containerregistry@v0.22.1/LICENSE /usr/share/doc/crane/LICENSE
COPY --from=build /src/target/release/hoardd /src/target/release/hoard /usr/local/bin/
COPY --from=web /web/dist /srv/hoard/web
# Fixes up the mounted folders' owners, then runs hoardd as an ordinary user (see the script).
COPY --chmod=755 deploy/entrypoint.sh /usr/local/bin/hoard-entrypoint
# For the NVIDIA Container Toolkit: which GPUs to pass in, and "graphics" so it mounts the Vulkan driver (the model
# thumbnail renderer's) and not only CUDA. CUDA base images set the first; this one isn't one, so without these
# `runtime: nvidia` passes nothing in. Ignored on hosts without the toolkit.
ENV NVIDIA_VISIBLE_DEVICES=all \
    NVIDIA_DRIVER_CAPABILITIES=graphics,compute,utility
# Without a GPU, model thumbnails are drawn by Mesa's lavapipe, which otherwise starts a thread for every core: four
# draw a thumbnail about as fast and leave the rest of the machine to the server and whatever else runs on it.
ENV LP_NUM_THREADS=4
# glibc gives every thread that allocates at once its own heap, up to eight per core, and seldom hands their freed
# memory back. Hoard's threads (requests, database, analysis, lavapipe) would hold hundreds of MB that way; four heaps
# keep that down without making the threads wait on each other.
ENV MALLOC_ARENA_MAX=4
ENV HOARD_LISTEN=0.0.0.0:4627 \
    HOARD_DATA_DIR=/config \
    HOARD_FILES_DIR=/library \
    HOARD_CACHE_DIR=/cache \
    HOARD_WEB_DIR=/srv/hoard/web
VOLUME /config
# http:// and https:// (Settings → Connection) share the TCP port; HTTP/3 uses UDP.
EXPOSE 4627 4627/udp
HEALTHCHECK CMD ["sh", "-c", "exec 3<>/dev/tcp/127.0.0.1/4627"]
# tini runs first, as the container's process 1, and reaps what the tools' own helpers leave when they're stopped
# (an Unreal Editor's shader compilers, Blender's children): a process 1 that doesn't kept them as zombies for good.
# -s also reaps when something else is process 1 (`docker run --init`).
ENTRYPOINT ["tini", "-s", "--", "hoard-entrypoint"]
CMD ["hoardd"]
