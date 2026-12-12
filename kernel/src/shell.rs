use alloc::string::String;
use core::hint::spin_loop;

use crate::{allocator, elf, fs, interrupts, scheduler, serial, serial_print, serial_println, usermode};

pub fn run() -> ! {
    serial_println!("Type 'help' for a list of commands.");

    let mut line = String::new();
    serial_print!("NEXUS> ");

    loop {
        if let Some(byte) = serial::try_read_byte() {
            match byte {
                b'\r' | b'\n' => {
                    serial_println!();
                    execute(line.trim());
                    line.clear();
                    serial_print!("NEXUS> ");
                }
                0x08 | 0x7F => {
                    if line.pop().is_some() {
                        serial_print!("\x08 \x08");
                    }
                }
                0x20..=0x7E => {
                    line.push(byte as char);
                    serial_print!("{}", byte as char);
                }
                _ => {}
            }
        } else {
            spin_loop();
        }
    }
}

fn execute(input: &str) {
    if input.is_empty() {
        return;
    }

    let mut parts = input.splitn(3, ' ');
    let cmd = parts.next().unwrap_or("");
    let arg1 = parts.next();
    let arg2 = parts.next();

    match cmd {
        "help" => {
            serial_println!("Available commands:");
            serial_println!("  help                - Show this help");
            serial_println!("  exec <file.elf>     - Load and execute an ELF64 binary in Ring 3");
            serial_println!("  ring3               - Run built-in Ring 3 syscall demo");
            serial_println!("  ls                  - List files in RAMFS");
            serial_println!("  cat <file>          - Print file contents");
            serial_println!("  write <file> <text> - Create or overwrite a file");
            serial_println!("  rm <file>           - Delete a file");
            serial_println!("  ps                  - Show kernel task table");
            serial_println!("  uptime              - Show hardware timer ticks and uptime");
            serial_println!("  mem                 - Show kernel heap configuration");
            serial_println!("  clear               - Clear terminal screen");
            serial_println!("  halt                - Halt the CPU");
        }
        "exec" => match arg1 {
            Some(name) => match fs::read_bytes(name) {
                Some(bytes) => {
                    if let Err(err) = elf::load_and_run(&bytes) {
                        serial_println!("exec: failed to load '{}': {}", name, err);
                    }
                }
                None => serial_println!("exec: '{}' not found", name),
            },
            None => serial_println!("Usage: exec <file.elf>"),
        },
        "ring3" => usermode::run_demo(),
        "ls" => {
            let entries = fs::list();
            if entries.is_empty() {
                serial_println!("(empty)");
            } else {
                for (name, size) in entries {
                    serial_println!("  {:<20} {} bytes", name, size);
                }
            }
        }
        "cat" => match arg1 {
            Some(name) => match fs::read(name) {
                Some(content) => serial_println!("{}", content),
                None => serial_println!("cat: '{}' not found", name),
            },
            None => serial_println!("Usage: cat <file>"),
        },
        "write" => match (arg1, arg2) {
            (Some(name), Some(content)) => {
                fs::write(name, content);
                serial_println!("Wrote {} bytes to '{}'", content.len(), name);
            }
            _ => serial_println!("Usage: write <file> <text>"),
        },
        "rm" => match arg1 {
            Some(name) => {
                if fs::remove(name) {
                    serial_println!("Removed '{}'", name);
                } else {
                    serial_println!("rm: '{}' not found", name);
                }
            }
            None => serial_println!("Usage: rm <file>"),
        },
        "ps" => scheduler::print_tasks(),
        "uptime" => {
            let ticks = interrupts::ticks();
            serial_println!("Uptime: ~{}s ({} PIT ticks)", ticks / 18, ticks);
        }
        "mem" => {
            serial_println!(
                "Kernel Heap: {} KiB mapped at {:#x}",
                allocator::HEAP_SIZE / 1024,
                allocator::HEAP_START
            );
        }
        "clear" => serial_print!("\x1b[2J\x1b[H"),
        "halt" => {
            serial_println!("System halted. Press Ctrl+A then X to exit QEMU.");
            loop {
                x86_64::instructions::hlt();
            }
        }
        _ => serial_println!("Unknown command: '{}'. Type 'help'.", cmd),
    }
}
