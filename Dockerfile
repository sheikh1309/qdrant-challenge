FROM lukemathwalker/cargo-chef:latest-rust-1.89-alpine AS chef

WORKDIR /app

RUN apk add --no-cache musl-dev pkgconfig openssl-dev openssl-libs-static

FROM chef AS planner

COPY . .

RUN cargo chef prepare

FROM chef AS builder

COPY --from=planner /app/recipe.json .

RUN cargo chef cook --release

COPY . .

RUN cargo build --release --bins && \
    strip target/release/qdrant-challenge target/release/benchmark

FROM gcr.io/distroless/static:nonroot

COPY --from=builder /app/target/release/qdrant-challenge /app/

COPY --from=builder /app/target/release/benchmark /app/

WORKDIR /app

EXPOSE 3000

ENV RUST_LOG=info

ENTRYPOINT ["/app/qdrant-challenge"]