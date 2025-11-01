# Use Alpine-based Rust image which includes musl by default
FROM rust:alpine AS builder

# Install build dependencies for Alpine
RUN apk add --no-cache musl-dev

# Set the working directory
WORKDIR /app

# Copy the Cargo.toml and Cargo.lock files
COPY Cargo.toml ./

# Create a dummy main.rs to build dependencies
RUN mkdir src && echo "fn main() {}" > src/main.rs

# Build dependencies (this layer will be cached if Cargo.toml doesn't change)
RUN cargo build --release
RUN rm src/main.rs

# Copy the actual source code
COPY src ./src

# Build the application statically
RUN cargo build --release

# Use scratch for the smallest possible image
FROM scratch

# Copy the static binary from the builder stage
COPY --from=builder /app/target/release/rust_hello_world_cloud_run /app

# Set the startup command
CMD ["/app"]