FROM rust:1.100-slim-trixie AS build

# View app name in Cargo.toml
ARG APP_NAME="fahrtenbuch-server"
ARG APP=/build/

WORKDIR /build

COPY Cargo.lock $APP
COPY Cargo.toml $APP

RUN mkdir src \
    && echo "// dummy file" > src/lib.rs \
    && cargo build --release

COPY migrations migrations
COPY src src
RUN cargo build --locked --release
RUN chmod +x ./target/release/$APP_NAME
RUN cp ./target/release/$APP_NAME /bin/server

FROM debian:trixie-slim AS final

RUN useradd \
    --home-dir "/nonexistent" \
    --shell "/sbin/nologin" \
    --no-create-home \
    --user-group \
    --uid "10001" \
    appuser
USER appuser

WORKDIR "/data"

COPY --from=build /bin/server /bin/
CMD ["/bin/server"]
