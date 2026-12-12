#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]

extern crate alloc;

mod allocator;
mod elf;
mod fs;
mod gdt;
mod interrupts;
mod memory;
mod scheduler;
mod serial;
mod shell;
mod usermode;

use bootloader_api::config::{BootloaderConfig, Mapping};
use bootloader_api::{entry_point, BootInfo};
use core::panic::PanicInfo;
use x86_64::VirtAddr;

pub static BOOTLOADER_CONFIG: BootloaderConfig = {
    let mut config = BootloaderConfig::new_default();
    config.mappings.physical_memory = Some(Mapping::Dynamic);
    config
};

entry_point!(kernel_main, config = &BOOTLOADER_CONFIG);

fn worker_alpha() {
    for step in 1..=2 {
        serial_println!("[TASK alpha] step {}/2", step);
        scheduler::yield_now();
    }
}

fn worker_beta() {
    for step in 1..=2 {
        serial_println!("[TASK beta ] step {}/2", step);
        scheduler::yield_now();
    }
}

fn kernel_main(boot_info: &'static mut BootInfo) -> ! {
    serial::init();

    serial_println!("================================");
    serial_println!("          NEXUS OS");
    serial_println!("================================");
    serial_println!();
    serial_println!("Architecture : x86_64");
    serial_println!("Boot mode    : UEFI");

    gdt::init();
    interrupts::init_idt();
    interrupts::init_pics();
    x86_64::instructions::interrupts::enable();
    serial_println!("[OK] GDT, IDT, and 8259 PIC initialized");

    let phys_mem_offset = boot_info
        .physical_memory_offset
        .into_option()
        .expect("physical memory mapping not enabled");

    let mut mapper = unsafe { memory::init(VirtAddr::new(phys_mem_offset)) };
    let mut frame_allocator =
        unsafe { memory::BootInfoFrameAllocator::init(&boot_info.memory_regions) };

    allocator::init_heap(&mut mapper, &mut frame_allocator).expect("heap initialization failed");
    serial_println!(
        "[OK] Kernel heap initialized ({} KiB)",
        allocator::HEAP_SIZE / 1024
    );

    usermode::init(&mut mapper, &mut frame_allocator).expect("usermode initialization failed");
    memory::register(mapper, frame_allocator);
    serial_println!("[OK] Ring 3 user space, syscalls, and ELF64 loader ready");

    fs::init();
    serial_println!("[OK] RAMFS initialized (hello.elf loaded)");

    scheduler::init();
    scheduler::spawn("worker_alpha", worker_alpha);
    scheduler::spawn("worker_beta", worker_beta);
    while scheduler::has_ready_tasks() {
        scheduler::yield_now();
    }
    serial_println!("[OK] Scheduler self-test complete");
    serial_println!();

    shell::run();
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    serial_println!("\n[KERNEL PANIC] {}", info);
    loop {
        x86_64::instructions::hlt();
    }
}
