#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]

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

    interrupts::init_idt();
    serial_println!("[OK] IDT loaded");

    // Self-test: trigger a real x86-64 breakpoint exception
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
