# NEXUS OS

A 64-bit, UEFI-booted, monolithic operating system written from scratch in `no_std` Rust and x86-64 Assembly, verified in QEMU with OVMF firmware.

## Features
- **UEFI Boot & Serial Console:** Bare-metal `x86_64-unknown-none` kernel with COM1 (`0x3F8`) UART I/O.
- **Hardware Protection & Interrupts:** GDT, TSS (dedicated IST double-fault stack + `RSP0` privilege stack), IDT (`#BP`, `#PF`, `#GP`, `#DF`), and remapped 8259 PIC timer interrupts.
- **Memory Management:** UEFI physical frame allocator, 4-level `OffsetPageTable` mapper, and 100 KiB dynamic kernel heap (`Box`, `Vec`, `String`, `BTreeMap`).
- **Multitasking:** Callee-saved x86-64 context switching with per-thread 8 KiB stacks and a round-robin scheduler.
- **RAMFS & Interactive Shell:** In-memory filesystem and `NEXUS>` serial shell (`help`, `ls`, `cat`, `write`, `rm`, `ps`, `uptime`, `mem`, `ring3`, `exec`, `clear`, `halt`).
- **Ring 3 User Mode & ELF64 Loader:** `int 0x80` syscall gate (`SYS_WRITE`, `SYS_EXIT`), `USER_ACCESSIBLE` page mapping, and runtime ELF64 `PT_LOAD` execution (`hello.elf`).

## Quick Start

    # Build user binaries, kernel, UEFI image, and boot interactively in QEMU
    ./run.sh

    # Run all foundation unit tests + automated headless QEMU integration tests
    ./test.sh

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
- [x] **M6 — Release v1.0.0:** Automated QEMU integration test suite, documentation, and tagged release
