#![no_std]
#![no_main]

use core::arch::asm;
use core::panic::PanicInfo;

fn sys_write(msg: &[u8]) {
    unsafe {
        asm!(
            "int 0x80",
            inout("rax") 1u64 => _,
            in("rdi") msg.as_ptr(),
            in("rsi") msg.len(),
            options(nostack)
        );
    }
}

fn sys_exit(code: u64) -> ! {
    unsafe {
        asm!(
            "int 0x80",
            in("rax") 60u64,
            in("rdi") code,
            options(noreturn)
        );
    }
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    sys_write(b"[ELF64] Hello from compiled Rust user binary (hello.elf)!\n");
    sys_write(b"[ELF64] Executing in Ring 3 with isolated user pages.\n");
    sys_exit(0);
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    sys_exit(1);
}
