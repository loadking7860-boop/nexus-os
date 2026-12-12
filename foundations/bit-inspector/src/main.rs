use std::env;

const PAGE_SIZE: u64 = 4096;
const PAGE_OFFSET_MASK: u64 = PAGE_SIZE - 1;
const PTE_ADDR_MASK: u64 = 0x000F_FFFF_FFFF_F000;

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
