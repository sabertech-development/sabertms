FROM rust:1-bookworm AS builder

RUN rustup target add wasm32-unknown-unknown \
    && cargo install trunk --locked

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY backend ./backend
COPY frontend ./frontend
COPY sabertms.png ./sabertms.png

RUN trunk build --release --config frontend/Trunk.toml
RUN find frontend/dist -type f \( -name '*.wasm' -o -name '*.js' -o -name '*.css' \) -exec gzip -k -9 {} \;
RUN CARGO_BUILD_JOBS=1 CARGO_PROFILE_RELEASE_CODEGEN_UNITS=256 cargo build --release -p broker-backend

FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/broker-backend /app/broker-backend
COPY --from=builder /app/frontend/dist /app/frontend/dist

ENV PORT=8080
ENV COOKIE_SECURE=true

EXPOSE 8080

CMD ["/app/broker-backend"]
