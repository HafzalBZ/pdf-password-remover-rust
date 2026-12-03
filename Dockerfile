FROM rust:1-bookworm
USER root
RUN apt-get update && apt-get install -y --no-install-recommends qpdf && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY . .
RUN cargo build --offline
CMD ["sh", "test.sh"]
