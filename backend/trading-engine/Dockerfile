FROM rust:1.75 as builder

WORKDIR /usr/src/app
COPY Cargo.toml Cargo.lock* ./
COPY common ../common
COPY trading-engine .

RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /usr/src/app/target/release/trading-engine /usr/local/bin/trading-engine
EXPOSE 8080
CMD ["trading-engine"]
