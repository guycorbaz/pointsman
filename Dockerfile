FROM rust:1.100.1-trixie AS build
WORKDIR /build
COPY . .
RUN cargo build --release --locked

FROM debian:trixie-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
COPY --from=build /build/target/release/pointsman /usr/local/bin/pointsman
# Writable without a mount, for a trial; an install mounts its own folder here.
RUN install --directory --owner=10001 --group=10001 /data
# Numeric, so that no account is needed and the installer can replace it with the NAS one.
USER 10001:10001
EXPOSE 8080
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s CMD ["pointsman", "healthcheck"]
ENTRYPOINT ["pointsman"]
