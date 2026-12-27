#!/bin/sh
# Checks the code and builds the Linux release binaries into ./out, the same way CI does.
# Only needs Docker.
set -eu
cd "$(dirname "$0")/.."

# Pinned, because the arm64 build fails with the C compiler in newer distributions.
IMAGE="rust:1.99-bookworm@sha256:e6f2cff35d0f309acf8433b4f05878ed77092602c5065cc81801177da0bb3a9c"

rm -rf out && mkdir out
docker run --rm -i --platform linux/amd64 -v "$PWD:/src:ro" -v "$PWD/out:/out" -w /src \
	-e CARGO_TARGET_DIR=/tmp/target \
	-e CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld \
	-e CC_aarch64_unknown_linux_musl=aarch64-linux-gnu-gcc \
	"$IMAGE" sh -eu <<'STEPS'
# the TLS library has C code, so each target needs a C compiler
apt-get update -qq
apt-get install -y -qq musl-tools gcc-aarch64-linux-gnu >/dev/null
rustup component add rustfmt clippy
rustup target add x86_64-unknown-linux-musl aarch64-unknown-linux-musl

cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings </dev/null
cargo test --locked </dev/null

cargo build --locked --release --target x86_64-unknown-linux-musl </dev/null
cargo build --locked --release --target aarch64-unknown-linux-musl </dev/null
cp /tmp/target/x86_64-unknown-linux-musl/release/hydrawise_exporter /out/hydrawise_exporter-linux-amd64
cp /tmp/target/aarch64-unknown-linux-musl/release/hydrawise_exporter /out/hydrawise_exporter-linux-arm64
cd /out && sha256sum hydrawise_exporter-* > SHA256SUMS
echo "build finished"
STEPS
