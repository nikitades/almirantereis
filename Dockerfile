FROM rust:1-slim AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY assets ./assets
COPY tests ./tests
RUN cargo build --release --locked && mkdir -p /data

FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=build /src/target/release/co2-aware /co2-aware
# History database lives in a volume mounted here; owned by the distroless nonroot user.
COPY --from=build --chown=65532:65532 /data /data
WORKDIR /
ENV CONFIG_PATH=/config/config.yaml \
    SECRETS_PATH=/config/secrets.yaml \
    RUST_LOG=info
ENTRYPOINT ["/co2-aware"]
