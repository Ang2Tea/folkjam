ARG RUST_VERSION=1.99
ARG APP_NAME=auth-service

FROM rust:${RUST_VERSION}-alpine AS build
ARG APP_NAME

WORKDIR /app

RUN apk add --no-cache clang lld musl-dev git libressl-dev

RUN --mount=type=bind,source=vending-service-api,target=vending-service-api \
    --mount=type=bind,source=vending-service-core,target=vending-service-core \
    --mount=type=bind,source=Cargo.toml,target=Cargo.toml \
    --mount=type=bind,source=Cargo.lock,target=Cargo.lock \
    --mount=type=bind,source=migrations,target=migrations \
    --mount=type=cache,target=/app/target/ \
    --mount=type=cache,target=/usr/local/cargo/git/db \
    --mount=type=cache,target=/usr/local/cargo/registry/ \
cargo build --locked --release --package ${APP_NAME} && \
cp ./target/release/$APP_NAME /bin/server



FROM alpine:latest AS final

ARG UID=10001
RUN adduser \
    --disabled-password \
    --gecos "" \
    --home "/nonexistent" \
    --shell "/sbin/nologin" \
    --no-create-home \
    --uid "${UID}" \
    appuser
USER appuser

WORKDIR /app

COPY --from=build /bin/server /app/
COPY ./appsetting.toml /app/appsetting.toml

CMD ["/app/server"]
