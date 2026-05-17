# =========================
# Etapa 1: Build
# =========================
FROM rust:1.88 as builder

WORKDIR /app

COPY . .

RUN cargo build --release

# =========================
# Etapa 2: Runtime
# =========================
FROM debian:bookworm-slim

WORKDIR /app

COPY --from=builder /app/target/release/hola_rust ./hola_rust

EXPOSE 3000

CMD ["./hola_rust"]