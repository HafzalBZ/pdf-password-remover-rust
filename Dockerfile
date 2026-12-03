FROM rust:1-bookworm
USER root
RUN ! command -v qpdf
WORKDIR /app
COPY . .
RUN cargo build --offline
CMD ["sh", "test.sh"]
