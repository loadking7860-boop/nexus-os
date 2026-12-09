use std::env;

const PAGE_SIZE: u64 = 4096; // 4 KiB = 2^12 bytes
const PAGE_OFFSET_MASK: u64 = PAGE_SIZE - 1; // 0xFFF (lower 12 bits)

fn parse_number(input: &str) -> Result<u64, String> {
    let cleaned = input.trim().replace('_', "");
    if let Some(hex) = cleaned.strip_prefix("0x").or_else(|| cleaned.strip_prefix("0X")) {
        u64::from_str_radix(hex, 16).map_err(|e| format!("Invalid hex '{}': {}", input, e))
    } else if let Some(bin) = cleaned.strip_prefix("0b").or_else(|| cleaned.strip_prefix("0B")) {
        u64::from_str_radix(bin, 2).map_err(|e| format!("Invalid binary '{}': {}", input, e))
    } else {
        cleaned.parse::<u64>().map_err(|e| format!("Invalid decimal '{}': {}", input, e))
    }
}

fn align_down(addr: u64, align: u64) -> u64 {
    addr & !(align - 1)
}

fn align_up(addr: u64, align: u64) -> u64 {
    (addr + align - 1) & !(align - 1)
}

fn main() {
    let arg = match env::args().nth(1) {
        Some(v) => v,
        None => {
            eprintln!("Usage: bit-inspector <decimal | 0xHEX | 0bBINARY>");
            eprintln!("Example: bit-inspector 0x0000_0000_0020_1045");
            std::process::exit(1);
        }
    };

    let val = match parse_number(&arg) {
        Ok(v) => v,
        Err(err) => {
            eprintln!("Error: {}", err);
            std::process::exit(1);
        }
    };

    let page_offset = val & PAGE_OFFSET_MASK;
    let p1_index = (val >> 12) & 0x1FF;
    let p2_index = (val >> 21) & 0x1FF;
    let p3_index = (val >> 30) & 0x1FF;
    let p4_index = (val >> 39) & 0x1FF;

    println!("=== NEXUS Bit & Address Inspector ===");
    println!("Decimal     : {}", val);
    println!("Hexadecimal : {:#018x}", val);
    println!("Binary (low): {:#034b}", val & 0xFFFF_FFFF);
    println!();
    println!("--- 4 KiB Page Alignment ---");
    println!("Page Frame  : {}", val / PAGE_SIZE);
    println!("Page Offset : {:#05x} ({} bytes)", page_offset, page_offset);
    println!("Align Down  : {:#018x}", align_down(val, PAGE_SIZE));
    println!("Align Up    : {:#018x}", align_up(val, PAGE_SIZE));
    println!();
    println!("--- x86-64 4-Level Page Table Indices ---");
    println!("P4 (PML4)   : {} ({:#x})", p4_index, p4_index);
    println!("P3 (PDPT)   : {} ({:#x})", p3_index, p3_index);
    println!("P2 (PD)     : {} ({:#x})", p2_index, p2_index);
    println!("P1 (PT)     : {} ({:#x})", p1_index, p1_index);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_alignment() {
        assert_eq!(align_down(0x1005, 4096), 0x1000);
        assert_eq!(align_up(0x1005, 4096), 0x2000);
        assert_eq!(align_up(0x2000, 4096), 0x2000);
    }

    #[test]
    fn test_parse_formats() {
        assert_eq!(parse_number("4096").unwrap(), 0x1000);
        assert_eq!(parse_number("0x1000").unwrap(), 4096);
        assert_eq!(parse_number("0b1_0000_0000_0000").unwrap(), 4096);
    }
}
