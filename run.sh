#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

echo "[1/3] Building NEXUS kernel (x86_64-unknown-none)..."
(cd "$ROOT_DIR/kernel" && cargo +nightly build --target x86_64-unknown-none)

echo "[2/3] Creating UEFI disk image..."
(cd "$ROOT_DIR/tools/image" && cargo run --quiet -- \
  "$ROOT_DIR/kernel/target/x86_64-unknown-none/debug/nexus-kernel" \
  "$ROOT_DIR/nexus-uefi.img")

echo "[3/3] Booting NEXUS OS in QEMU (Ctrl+A then X to exit)..."
qemu-system-x86_64 \
  -drive if=pflash,format=raw,readonly=on,file=/usr/share/OVMF/OVMF_CODE_4M.fd \
  -drive format=raw,file="$ROOT_DIR/nexus-uefi.img" \
  -serial mon:stdio \
  -display none
