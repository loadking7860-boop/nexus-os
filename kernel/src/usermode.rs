use core::arch::global_asm;
use core::sync::atomic::{AtomicBool, Ordering};
use x86_64::structures::paging::mapper::MapToError;
use x86_64::structures::paging::{FrameAllocator, Mapper, Page, PageTableFlags, Size4KiB};
use x86_64::VirtAddr;

use crate::{gdt, serial_print, serial_println};

const USER_CODE_ADDR: u64 = 0x0000_1000_0000_0000;
const USER_STACK_ADDR: u64 = 0x0000_1000_0001_0000;
const USER_STACK_TOP: u64 = USER_STACK_ADDR + 4096 - 16;

const SYS_WRITE: u64 = 1;
const SYS_EXIT: u64 = 60;

static INITIALIZED: AtomicBool = AtomicBool::new(false);

#[no_mangle]
static mut KERNEL_RETURN_RSP: u64 = 0;

global_asm!(
    ".global enter_ring3",
    "enter_ring3:",
    "push rbp",
    "push rbx",
    "push r12",
    "push r13",
    "push r14",
    "push r15",
    "mov [rip + KERNEL_RETURN_RSP], rsp",
    "push rcx",        // SS (user data, RPL=3)
    "push rsi",        // RSP (user stack top)
    "push 0x202",      // RFLAGS (IF=1, reserved bit 1=1)
    "push rdx",        // CS (user code, RPL=3)
    "push rdi",        // RIP (user entry)
    "iretq",

    ".global exit_ring3_to_kernel",
    "exit_ring3_to_kernel:",
    "mov rsp, [rip + KERNEL_RETURN_RSP]",
    "pop r15",
    "pop r14",
    "pop r13",
    "pop r12",
    "pop rbx",
    "pop rbp",
    "sti",
    "ret",

    ".global syscall_entry",
    "syscall_entry:",
    "push rcx",
    "push rdx",
    "push rsi",
    "push rdi",
    "push r8",
    "push r9",
    "push r10",
    "push r11",
    "push rbp",
    // Map (rax, rdi, rsi, rdx) -> System V args (rdi, rsi, rdx, rcx)
    "mov rcx, rdx",
    "mov rdx, rsi",
    "mov rsi, rdi",
    "mov rdi, rax",
    "call syscall_dispatch",
    "pop rbp",
    "pop r11",
    "pop r10",
    "pop r9",
    "pop r8",
    "pop rdi",
    "pop rsi",
    "pop rdx",
    "pop rcx",
    "iretq",
);

extern "C" {
    fn enter_ring3(rip: u64, rsp: u64, cs: u64, ss: u64);
    fn exit_ring3_to_kernel() -> !;
    fn syscall_entry();
}

pub fn syscall_entry_addr() -> u64 {
    syscall_entry as *const () as u64
}

#[no_mangle]
extern "C" fn syscall_dispatch(num: u64, arg1: u64, arg2: u64, _arg3: u64) -> u64 {
    match num {
        SYS_WRITE => {
            let ptr = arg1;
            let len = arg2 as usize;
            // Ensure pointer stays in lower-half user address space
            if ptr == 0 || ptr >= 0x0000_8000_0000_0000 || len > 4096 {
                return u64::MAX;
            }
            let slice = unsafe { core::slice::from_raw_parts(ptr as *const u8, len) };
            if let Ok(text) = core::str::from_utf8(slice) {
                serial_print!("{}", text);
                len as u64
            } else {
                u64::MAX
            }
        }
        SYS_EXIT => {
            serial_println!("[KERNEL] Ring 3 process exited via SYS_EXIT (code={})", arg1);
            unsafe { exit_ring3_to_kernel() }
        }
        _ => {
            serial_println!("[KERNEL] Unknown syscall #{}", num);
            u64::MAX
        }
    }
}

pub fn init(
    mapper: &mut impl Mapper<Size4KiB>,
    frame_allocator: &mut impl FrameAllocator<Size4KiB>,
) -> Result<(), MapToError<Size4KiB>> {
    let user_flags =
        PageTableFlags::PRESENT | PageTableFlags::WRITABLE | PageTableFlags::USER_ACCESSIBLE;

    for addr in [USER_CODE_ADDR, USER_STACK_ADDR] {
        let page = Page::containing_address(VirtAddr::new(addr));
        let frame = frame_allocator
            .allocate_frame()
            .ok_or(MapToError::FrameAllocationFailed)?;
        unsafe {
            mapper.map_to(page, frame, user_flags, frame_allocator)?.flush();
        }
    }

    // Minimal x86-64 Ring 3 program:
    //   SYS_WRITE(msg, len) via int 0x80
    //   SYS_EXIT(42)        via int 0x80
    let msg = b"[RING 3] Hello from User Mode via int 0x80!\n";
    let len_bytes = (msg.len() as u32).to_le_bytes();
    let code: [u8; 33] = [
        0xb8, 0x01, 0x00, 0x00, 0x00, // mov eax, 1 (SYS_WRITE)
        0x48, 0x8d, 0x3d, 0x15, 0x00, 0x00, 0x00, // lea rdi, [rip + 21]
        0xbe, len_bytes[0], len_bytes[1], len_bytes[2], len_bytes[3], // mov esi, msg.len()
        0xcd, 0x80, // int 0x80
        0xb8, 0x3c, 0x00, 0x00, 0x00, // mov eax, 60 (SYS_EXIT)
        0xbf, 0x2a, 0x00, 0x00, 0x00, // mov edi, 42
        0xcd, 0x80, // int 0x80
        0xeb, 0xfe, // jmp $
    ];

    unsafe {
        let dest = USER_CODE_ADDR as *mut u8;
        core::ptr::copy_nonoverlapping(code.as_ptr(), dest, code.len());
        core::ptr::copy_nonoverlapping(msg.as_ptr(), dest.add(code.len()), msg.len());
    }

    INITIALIZED.store(true, Ordering::Release);
    Ok(())
}

pub fn run_demo() {
    if !INITIALIZED.load(Ordering::Acquire) {
        serial_println!("[KERNEL] User mode not initialized");
        return;
    }
    let (user_cs, user_ss) = gdt::user_selectors();
    serial_println!(
        "[KERNEL] Entering Ring 3 (RIP={:#x}, RSP={:#x}, CS={:#x}, SS={:#x})",
        USER_CODE_ADDR,
        USER_STACK_TOP,
        user_cs.0,
        user_ss.0
    );
    unsafe {
        enter_ring3(USER_CODE_ADDR, USER_STACK_TOP, user_cs.0 as u64, user_ss.0 as u64);
    }
}

pub fn enter_at(entry_rip: u64) {
    if !INITIALIZED.load(Ordering::Acquire) {
        serial_println!("[KERNEL] User mode not initialized");
        return;
    }
    let (user_cs, user_ss) = gdt::user_selectors();
    serial_println!(
        "[KERNEL] Jumping to ELF entry (RIP={:#x}, RSP={:#x}, CS={:#x})",
        entry_rip,
        USER_STACK_TOP,
        user_cs.0
    );
    unsafe {
        enter_ring3(entry_rip, USER_STACK_TOP, user_cs.0 as u64, user_ss.0 as u64);
    }
}

