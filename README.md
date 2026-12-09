# NEXUS OS

A 64-bit, UEFI-booted, monolithic operating system written in Rust (`no_std`) with minimal x86-64 Assembly, built from first principles and tested in QEMU.

## Target Platform
- **Architecture:** x86-64
- **Boot Mode:** UEFI
- **Interface:** Terminal-first (serial + text console)
- **Emulator:** QEMU (`qemu-system-x86_64` + OVMF)

## Milestones
- [ ] **M0 — Foundations:** Rust ownership, bitwise math, memory allocator simulator, scheduler simulator
- [ ] **M1 — First Boot:** UEFI boot in QEMU with serial output
- [ ] **M2 — Core Kernel:** IDT, CPU exceptions, timer interrupts, frame allocator, paging, kernel heap
- [ ] **M3 — Multitasking:** Kernel threads, context switching, round-robin scheduler
- [ ] **M4 — Storage & Shell:** VFS, RAMFS, virtual disk driver, interactive `NEXUS>` shell
- [ ] **M5 — User Programs:** Ring 3 user mode, syscalls, ELF loader, process isolation
- [ ] **M6 — Product Release:** Automated QEMU tests, documentation, bootable ISO
