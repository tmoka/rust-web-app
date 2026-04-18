FROM rust:1.94.1-slim-bookworm AS builder
WORKDIR /app
COPY . .

ENV SQLX_OFFLINE=true

RUN cargo build --release

FROM debian:bookworm-slim
WORKDIR /app
COPY --from=builder /app/target/release/rust-web-app /app/rust-web-app

EXPOSE 3000
CMD ["./rust-web-app"] 
