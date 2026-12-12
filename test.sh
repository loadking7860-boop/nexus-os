#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

echo "[1/4] Running Milestone 0 foundation unit tests..."
(cd "$ROOT_DIR/foundations/bit-inspector" && cargo test --quiet)
(cd "$ROOT_DIR/foundations/frame-allocator" && cargo test --quiet)

echo "[2/4] Building user-space ELF64 binary (hello.elf)..."
(cd "$ROOT_DIR/userspace/hello" && cargo +nightly build --release --quiet)

echo "[3/4] Building NEXUS kernel and UEFI disk image..."
(cd "$ROOT_DIR/kernel" && cargo +nightly build --target x86_64-unknown-none --quiet)
(cd "$ROOT_DIR/tools/image" && cargo run --quiet -- \
  "$ROOT_DIR/kernel/target/x86_64-unknown-none/debug/nexus-kernel" \
  "$ROOT_DIR/nexus-uefi.img")

echo "[4/4] Running automated QEMU integration tests..."
python3 "$ROOT_DIR/tests/qemu_smoke.py"
