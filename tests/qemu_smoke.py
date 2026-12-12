#!/usr/bin/env python3
import os
import select
import subprocess
import sys
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
IMG = os.path.join(ROOT, "nexus-uefi.img")
OVMF = next(f for f in ["/usr/share/OVMF/OVMF_CODE_4M.fd", "/usr/share/OVMF/OVMF_CODE.fd"] if os.path.exists(f))

def read_until(proc, marker, timeout=20.0):
    fd = proc.stdout.fileno()
    buf = ""
    deadline = time.time() + timeout
    while time.time() < deadline:
        ready, _, _ = select.select([fd], [], [], 0.2)
        if ready:
            chunk = os.read(fd, 4096)
            if not chunk:
                break
            buf += chunk.decode("utf-8", errors="replace")
            if marker in buf:
                return buf
    raise TimeoutError(f"Timed out waiting for {marker!r}.\nCaptured:\n{buf}")

def run_cmd(proc, cmd, expected_items):
    proc.stdin.write((cmd + "\n").encode("utf-8"))
    proc.stdin.flush()
    out = read_until(proc, "NEXUS> ", timeout=10.0)
    for expected in expected_items:
        if expected not in out:
            raise AssertionError(f"Command {cmd!r} missing {expected!r}.\nOutput:\n{out}")
    print(f"  [PASS] shell '{cmd}'")

def main():
    cmd = [
        "qemu-system-x86_64",
        "-drive", f"if=pflash,format=raw,readonly=on,file={OVMF}",
        "-drive", f"format=raw,file={IMG}",
        "-serial", "stdio",
        "-display", "none",
        "-no-reboot",
    ]
    proc = subprocess.Popen(
        cmd,
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
    )
    try:
        boot_log = read_until(proc, "NEXUS> ", timeout=25.0)
        for check in [
            "[OK] GDT, IDT, and 8259 PIC initialized",
            "[OK] Kernel heap initialized",
            "[OK] Ring 3 user space, syscalls, and ELF64 loader ready",
            "[OK] RAMFS initialized (hello.elf loaded)",
            "[OK] Scheduler self-test complete",
        ]:
            if check not in boot_log:
                raise AssertionError(f"Boot check missing: {check!r}\n{boot_log}")
        print("  [PASS] UEFI boot & kernel subsystem self-tests")

        run_cmd(proc, "ls", ["README.txt", "hello.elf"])
        run_cmd(proc, "write ci.txt nexus_ok", ["Wrote 8 bytes to 'ci.txt'"])
        run_cmd(proc, "cat ci.txt", ["nexus_ok"])
        run_cmd(proc, "rm ci.txt", ["Removed 'ci.txt'"])
        run_cmd(proc, "ring3", ["[RING 3] Hello from User Mode via int 0x80!", "code=42"])
        run_cmd(proc, "exec hello.elf", ["[ELF64] Hello from compiled Rust user binary (hello.elf)!", "code=0"])
        run_cmd(proc, "ps", ["worker_alpha", "Finished"])
        print("\nALL NEXUS OS QEMU INTEGRATION TESTS PASSED.")
    finally:
        proc.terminate()
        try:
            proc.wait(timeout=3)
        except subprocess.TimeoutExpired:
            proc.kill()

if __name__ == "__main__":
    main()
