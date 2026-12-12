#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]

extern crate alloc;

mod allocator;
mod gdt;
mod interrupts;
mod memory;
mod serial;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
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
    let mut frame_allocator = unsafe { memory::BootInfoFrameAllocator::init(&boot_info.memory_regions) };
    let usable_frames = frame_allocator.usable_frame_count();
    serial_println!(
        "[OK] Frame allocator ready ({} usable frames / {} MiB)",
        usable_frames,
        (usable_frames * 4) / 1024
    );

    allocator::init_heap(&mut mapper, &mut frame_allocator).expect("heap initialization failed");
    serial_println!(
        "[OK] Kernel heap initialized ({} KiB at {:#x})",
        allocator::HEAP_SIZE / 1024,
        allocator::HEAP_START
    );

    // Self-test: dynamic heap allocations in no_std
    let heap_val = Box::new(42u64);
    let mut nums = Vec::new();
    for i in 0..8 {
        nums.push(i * i);
    }
    let msg = String::from("Dynamic heap works in NEXUS OS");

    serial_println!("[OK] Heap Box    : {} at {:p}", *heap_val, heap_val);
    serial_println!("[OK] Heap Vec    : {:?} at {:p}", nums, nums.as_slice());
    serial_println!("[OK] Heap String : \"{}\"", msg);
    serial_println!();
    serial_println!("NEXUS is alive.");

    loop {
        x86_64::instructions::hlt();
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    serial_println!("\n[KERNEL PANIC] {}", info);
    loop {
        x86_64::instructions::hlt();
    }
}
