FROM rust:1-slim AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY tests ./tests
RUN cargo build --release --locked

FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=build /src/target/release/co2-aware /co2-aware
ENV CONFIG_PATH=/config/config.yaml \
    SECRETS_PATH=/config/secrets.yaml \
    RUST_LOG=info
ENTRYPOINT ["/co2-aware"]
