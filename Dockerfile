FROM docker.io/library/rust:1.93-bookworm AS build
WORKDIR /work
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY rust-server/ rust-server/
RUN cargo build --locked --release -p coexecutive

FROM docker.io/library/debian:bookworm-slim
RUN groupadd -g 1000 coexecutive && useradd -u 1000 -g 1000 -M coexecutive
COPY --from=build /work/target/release/coexecutive /usr/local/bin/coexecutive
ARG COEXECUTIVE_VERSION=development
ARG COEXECUTIVE_COMMIT=development
LABEL org.opencontainers.image.version="${COEXECUTIVE_VERSION}" \
      org.opencontainers.image.revision="${COEXECUTIVE_COMMIT}" \
      org.opencontainers.image.source="https://github.com/ottojung/coexecutive" \
      org.opencontainers.image.licenses="AGPL-3.0-or-later"
USER 1000:1000
ENTRYPOINT ["/usr/local/bin/coexecutive"]
