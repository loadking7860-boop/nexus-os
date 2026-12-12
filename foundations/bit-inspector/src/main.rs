use std::env;

const PAGE_SIZE: u64 = 4096; // 4 KiB = 2^12 bytes
const PAGE_OFFSET_MASK: u64 = PAGE_SIZE - 1; // 0xFFF (lower 12 bits)
const PTE_ADDR_MASK: u64 = 0x000F_FFFF_FFFF_F000; // bits 12..=51

// x86-64 Page Table Entry (PTE) hardware flag bits
const FLAG_PRESENT: u64 = 1 << 0;
const FLAG_WRITABLE: u64 = 1 << 1;
const FLAG_USER: u64 = 1 << 2;
const FLAG_WRITE_THROUGH: u64 = 1 << 3;
const FLAG_NO_CACHE: u64 = 1 << 4;
const FLAG_ACCESSED: u64 = 1 << 5;
const FLAG_DIRTY: u64 = 1 << 6;
const FLAG_HUGE_PAGE: u64 = 1 << 7;
const FLAG_GLOBAL: u64 = 1 << 8;
const FLAG_NO_EXECUTE: u64 = 1 << 63;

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

fn pte_phys_addr(entry: u64) -> u64 {
    entry & PTE_ADDR_MASK
}

fn decode_pte_flags(entry: u64) -> Vec<&'static str> {
    let table = [
        (FLAG_PRESENT, "PRESENT"),
        (FLAG_WRITABLE, "WRITABLE"),
        (FLAG_USER, "USER_ACCESSIBLE"),
        (FLAG_WRITE_THROUGH, "WRITE_THROUGH"),
        (FLAG_NO_CACHE, "NO_CACHE"),
        (FLAG_ACCESSED, "ACCESSED"),
        (FLAG_DIRTY, "DIRTY"),
        (FLAG_HUGE_PAGE, "HUGE_PAGE"),
        (FLAG_GLOBAL, "GLOBAL"),
        (FLAG_NO_EXECUTE, "NO_EXECUTE (NX)"),
    ];
    table
        .iter()
        .filter_map(|&(mask, name)| if entry & mask != 0 { Some(name) } else { None })
        .collect()
}

fn inspect_address(val: u64) {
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

fn inspect_pte(entry: u64) {
    let phys = pte_phys_addr(entry);
    let flags = decode_pte_flags(entry);

    println!("=== NEXUS x86-64 Page Table Entry (PTE) ===");
    println!("Raw Entry   : {:#018x}", entry);
    println!("Phys Frame  : {:#018x} (frame #{})", phys, phys / PAGE_SIZE);
    println!(
        "Privilege   : {}",
        if entry & FLAG_USER != 0 { "Ring 3 (User)" } else { "Ring 0 (Kernel only)" }
    );
    println!(
        "Access      : {} / {}",
        if entry & FLAG_WRITABLE != 0 { "Read+Write" } else { "Read-Only" },
        if entry & FLAG_NO_EXECUTE != 0 { "Non-Executable" } else { "Executable" }
    );
    println!(
        "Active Flags: {}",
        if flags.is_empty() { "NONE (unmapped)".to_string() } else { flags.join(" | ") }
    );
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let (pte_mode, raw) = match args.as_slice() {
        [flag, val] if flag == "--pte" => (true, val.as_str()),
        [val] => (false, val.as_str()),
        _ => {
            eprintln!("Usage:");
            eprintln!("  bit-inspector <decimal | 0xHEX | 0bBINARY>");
            eprintln!("  bit-inspector --pte <0xHEX_PTE_ENTRY>");
            std::process::exit(1);
        }
    };

    let val = match parse_number(raw) {
        Ok(v) => v,
        Err(err) => {
            eprintln!("Error: {}", err);
            std::process::exit(1);
        }
    };

    if pte_mode {
        inspect_pte(val);
    } else {
        inspect_address(val);
    }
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

    #[test]
    fn test_pte_decoding() {
        // Kernel RW, Non-Executable page mapped to physical frame 0x201000
        let entry = 0x8000_0000_0020_1003;
        assert_eq!(pte_phys_addr(entry), 0x0000_0000_0020_1000);
        assert_eq!(
            decode_pte_flags(entry),
            vec!["PRESENT", "WRITABLE", "NO_EXECUTE (NX)"]
        );
    }
}
