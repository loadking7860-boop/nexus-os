#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]

mod gdt;
mod interrupts;
mod serial;

use bootloader_api::{entry_point, BootInfo};
use core::panic::PanicInfo;

entry_point!(kernel_main);

fn kernel_main(boot_info: &'static mut BootInfo) -> ! {
    serial::init();

    serial_println!("================================");
    serial_println!("          NEXUS OS");
    serial_println!("================================");
    serial_println!();
    serial_println!("Architecture : x86_64");
    serial_println!("Boot mode    : UEFI");
    serial_println!("[OK] Kernel loaded");
    serial_println!("[OK] Serial output initialized");
    serial_println!(
        "[OK] UEFI memory map detected ({} regions)",
        boot_info.memory_regions.len()
    );

    gdt::init();
    serial_println!("[OK] GDT and TSS loaded (IST #0 ready)");

    interrupts::init_idt();
    serial_println!("[OK] IDT loaded");

    interrupts::init_pics();
    x86_64::instructions::interrupts::enable();
    serial_println!("[OK] 8259 PIC initialized and hardware interrupts enabled");

    x86_64::instructions::interrupts::int3();
    serial_println!("[OK] Recovered from breakpoint exception (int3)");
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
