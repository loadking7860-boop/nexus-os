# NEXUS OS

[![NEXUS OS CI](https://github.com/YOUR_USERNAME/nexus-os/actions/workflows/ci.yml/badge.svg)](https://github.com/YOUR_USERNAME/nexus-os/actions/workflows/ci.yml)
![Arch](https://img.shields.io/badge/arch-x86__64-blue)
![Boot](https://img.shields.io/badge/boot-UEFI-informational)
![Rust](https://img.shields.io/badge/rust-no__std%20nightly-orange)

A 64-bit, UEFI-booted, monolithic operating system written from scratch in `no_std` Rust and x86-64 Assembly, verified end-to-end in QEMU with OVMF firmware.

## System Architecture

```mermaid
flowchart TB
    FW[OVMF UEFI Firmware] --> BL[bootloader 0.11.17]
    BL --> KM[kernel_main - Ring 0]
    subgraph Kernel["NEXUS Monolithic Kernel (x86_64-unknown-none)"]
        direction LR
        CPU[GDT / TSS / IDT / 8259 PIC]
        MEM[UEFI Frame Allocator & 100 KiB Heap]
        SCHED[Context Switch & Round-Robin Scheduler]
        FS[RAMFS & COM1 Serial Shell]
        ELF[ELF64 Loader & int 0x80 Syscall Gate]
    end
    KM --> Kernel
    ELF -- "iretq (CS=0x23, SS=0x1b)" --> U[Ring 3 User Space: hello.elf]
    U -- "int 0x80 (SYS_WRITE / SYS_EXIT)" --> ELF
```

## Virtual Memory Layout

| Virtual Address | Region | Privilege | Purpose |
| :--- | :--- | :--- | :--- |
| `0x0000_1000_0000_0000` | User Code (4 KiB) | Ring 3 | Built-in `ring3` syscall demo |
| `0x0000_1000_0001_0000` | User Stack (4 KiB) | Ring 3 | User-mode stack (`RSP` top `...10ff0`) |
| `0x0000_1000_0002_0000` | ELF64 `PT_LOAD` | Ring 3 | Runtime-mapped `hello.elf` segments |
| `0x0000_4444_4444_0000` | Kernel Heap (100 KiB) | Ring 0 | `linked_list_allocator` (`Box`, `Vec`, `BTreeMap`) |
| Dynamic Offset | Physical RAM Map | Ring 0 | `OffsetPageTable` access to UEFI frames |

## Syscall ABI (`int 0x80`)

| `RAX` | Syscall | Arguments | Behavior |
| :--- | :--- | :--- | :--- |
| `1` | `SYS_WRITE` | `RDI = ptr`, `RSI = len` | Validates lower-half pointer and writes UTF-8 to COM1 |
| `60` | `SYS_EXIT` | `RDI = exit_code` | Terminates Ring 3 process and restores kernel shell |

## Quick Start

```bash
# Build user binaries, kernel, UEFI image, and boot interactively in QEMU
./run.sh

# Run all foundation unit tests + automated headless QEMU integration tests
./test.sh
```

*(Press `Ctrl+A` then `X` to exit QEMU.)*

## Repository Layout
- `kernel/` — Bare-metal x86-64 Rust kernel (`gdt`, `interrupts`, `memory`, `allocator`, `scheduler`, `fs`, `usermode`, `elf`, `shell`, `serial`)
- `userspace/hello/` — Standalone `no_std` Rust Ring 3 ELF64 user program
- `tools/image/` — UEFI FAT disk-image builder (`bootloader`)
- `foundations/` — Milestone 0 bit/PTE inspector and bitmap frame allocator simulator
- `tests/qemu_smoke.py` — Automated end-to-end QEMU integration test suite

## Milestones
- [x] **M0 — Foundations:** Bit/PTE inspector and bitmap physical frame allocator simulator
- [x] **M1 — First Boot:** UEFI boot in QEMU with COM1 serial output
- [x] **M2 — Core Kernel:** GDT/TSS, IDT exceptions, 8259 PIC timer, UEFI frame allocator, kernel heap
- [x] **M3 — Multitasking:** Kernel threads, x86-64 context switching, round-robin scheduler
- [x] **M4 — Storage & Shell:** In-memory RAMFS and interactive `NEXUS>` shell
- [x] **M5 — User Programs:** Ring 3 user mode, `int 0x80` syscalls, ELF64 loader (`hello.elf`)
- [x] **M6 — Release v1.0.0:** Automated QEMU integration test suite, GitHub Actions CI, and tagged release
