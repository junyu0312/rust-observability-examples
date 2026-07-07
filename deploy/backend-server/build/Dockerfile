ARG IMAGE_WORKING_DIR=/home/devops
FROM lukemathwalker/cargo-chef:latest-rust-1.86.0-bookworm AS chef
ARG IMAGE_WORKING_DIR

WORKDIR ${IMAGE_WORKING_DIR}

RUN rustup toolchain install nightly-2025-10-12 && \
    rustup default nightly-2025-10-12

FROM chef AS planner
COPY . .
RUN cd backend-server && cargo chef prepare --recipe-path recipe.json


FROM chef AS builder
ARG IMAGE_WORKING_DIR
RUN apt-get update && apt-get install -y protobuf-compiler libclang-dev
# Copy path dependencies first (for cargo chef cook)
COPY common common
COPY protos protos
# Copy recipe and cook dependencies
COPY --from=planner ${IMAGE_WORKING_DIR}/backend-server/recipe.json backend-server/recipe.json
RUN cd backend-server && cargo chef cook --release --recipe-path recipe.json
# Copy full source and build
COPY backend-server backend-server
RUN cd backend-server && cargo build --release --bin backend-server


FROM debian:bookworm-20250929-slim
ARG IMAGE_WORKING_DIR

RUN apt-get update && \
    apt-get install -y libssl-dev libssl3 ca-certificates

WORKDIR ${IMAGE_WORKING_DIR}

COPY --from=builder ${IMAGE_WORKING_DIR}/backend-server/target/release/backend-server .

EXPOSE 50051
CMD ["./backend-server"]
