# SPDX-License-Identifier: Apache-2.0
FROM node:24-bookworm-slim@sha256:57701ab7c5e907b8a28c043c4ae5dad66156fc2016bc05602f07d688cf2c0202 AS node
FROM rust:1.100.1-bookworm@sha256:ee8a3230f0354f37138a93947f3e75893448215e160623e125340aa2da114b1d AS development
COPY --from=node /usr/local/bin/node /usr/local/bin/node
ENV CARGO_BUILD_JOBS=4 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
WORKDIR /lab
COPY rust-toolchain.toml ./
RUN rustup show active-toolchain && cargo --version && node --version && git --version && make --version

FROM development AS tests
COPY . .
CMD ["make", "test"]
