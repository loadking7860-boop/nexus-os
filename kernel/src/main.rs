#![no_std]
#![no_main]

mod serial;

use bootloader_api::{entry_point, BootInfo};
use core::arch::asm;
use core::fmt::Write;
use core::panic::PanicInfo;
use serial::SerialPort;

entry_point!(kernel_main);

fn kernel_main(boot_info: &'static mut BootInfo) -> ! {
    let mut serial = SerialPort;
    serial.init();

    let _ = writeln!(serial, "================================");
    let _ = writeln!(serial, "          NEXUS OS");
    let _ = writeln!(serial, "================================");
    let _ = writeln!(serial);
    let _ = writeln!(serial, "Architecture : x86_64");
    let _ = writeln!(serial, "Boot mode    : UEFI");
    let _ = writeln!(serial, "Kernel       : Initializing");
    let _ = writeln!(serial);
    let _ = writeln!(serial, "[OK] Kernel loaded");
    let _ = writeln!(serial, "[OK] Serial output initialized");
    let _ = writeln!(
        serial,
        "[OK] UEFI memory map detected ({} regions)",
        boot_info.memory_regions.len()
    );
    let _ = writeln!(serial);
    let _ = writeln!(serial, "NEXUS is alive.");

    loop {
        unsafe { asm!("hlt") };
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    let mut serial = SerialPort;
    let _ = writeln!(serial, "\n[KERNEL PANIC] {}", info);
    loop {
        unsafe { asm!("hlt") };
    }
}
