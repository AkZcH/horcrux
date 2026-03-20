# Build stage
FROM rust:1.85 AS builder
WORKDIR /app
COPY . .
RUN cargo build --release -p horcrux-holder -p horcrux-vault -p horcrux-cli

# Runtime stage
FROM debian:bookworm-slim
WORKDIR /app

COPY --from=builder /app/target/release/horcrux-holder .
COPY --from=builder /app/target/release/horcrux-vault .
COPY --from=builder /app/target/release/horcrux-cli .

CMD ["./horcrux-cli"]
