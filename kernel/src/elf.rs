use core::mem::size_of;
use core::ptr::{copy_nonoverlapping, read_unaligned, write_bytes};
use x86_64::structures::paging::{FrameAllocator, Mapper, Page, PageTableFlags, Size4KiB};
use x86_64::VirtAddr;

use crate::{memory, serial_println, usermode};

const ELF_MAGIC: [u8; 4] = [0x7F, b'E', b'L', b'F'];
const ELF_CLASS_64: u8 = 2;
const EM_X86_64: u16 = 62;
const PT_LOAD: u32 = 1;
const USER_SPACE_LIMIT: u64 = 0x0000_8000_0000_0000;

#[repr(C)]
#[derive(Clone, Copy)]
struct Elf64Ehdr {
    e_ident: [u8; 16],
    e_type: u16,
    e_machine: u16,
    e_version: u32,
    e_entry: u64,
    e_phoff: u64,
    e_shoff: u64,
    e_flags: u32,
    e_ehsize: u16,
    e_phentsize: u16,
    e_phnum: u16,
    e_shentsize: u16,
    e_shnum: u16,
    e_shstrndx: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Elf64Phdr {
    p_type: u32,
    p_flags: u32,
    p_offset: u64,
    p_vaddr: u64,
    p_paddr: u64,
    p_filesz: u64,
    p_memsz: u64,
    p_align: u64,
}

pub fn load_and_run(data: &[u8]) -> Result<(), &'static str> {
    if data.len() < size_of::<Elf64Ehdr>() {
        return Err("file too small to be ELF64");
    }

    let ehdr = unsafe { read_unaligned(data.as_ptr() as *const Elf64Ehdr) };
    if ehdr.e_ident[0..4] != ELF_MAGIC {
        return Err("invalid ELF magic");
    }
    if ehdr.e_ident[4] != ELF_CLASS_64 {
        return Err("not a 64-bit ELF");
    }
    if ehdr.e_machine != EM_X86_64 {
        return Err("not an x86-64 ELF");
    }
    if ehdr.e_entry == 0 || ehdr.e_entry >= USER_SPACE_LIMIT {
        return Err("entry point outside user address space");
    }

    let phoff = ehdr.e_phoff as usize;
    let phentsize = ehdr.e_phentsize as usize;
    let phnum = ehdr.e_phnum as usize;
    if phentsize < size_of::<Elf64Phdr>() || phoff + phentsize * phnum > data.len() {
        return Err("invalid program header table");
    }

    let user_flags =
        PageTableFlags::PRESENT | PageTableFlags::WRITABLE | PageTableFlags::USER_ACCESSIBLE;

    for i in 0..phnum {
        let phdr_ptr = unsafe { data.as_ptr().add(phoff + i * phentsize) as *const Elf64Phdr };
        let phdr = unsafe { read_unaligned(phdr_ptr) };
        if phdr.p_type != PT_LOAD || phdr.p_memsz == 0 {
            continue;
        }

        let vaddr_end = phdr.p_vaddr.checked_add(phdr.p_memsz).ok_or("segment overflow")?;
        if phdr.p_vaddr == 0 || vaddr_end >= USER_SPACE_LIMIT {
            return Err("segment outside user address space");
        }
        let file_end = (phdr.p_offset as usize)
            .checked_add(phdr.p_filesz as usize)
            .ok_or("file offset overflow")?;
        if file_end > data.len() {
            return Err("segment extends past EOF");
        }

        memory::with_memory(|mapper, frame_allocator| -> Result<(), &'static str> {
            let start_page: Page<Size4KiB> = Page::containing_address(VirtAddr::new(phdr.p_vaddr));
            let end_page: Page<Size4KiB> = Page::containing_address(VirtAddr::new(vaddr_end - 1));

            for page in Page::range_inclusive(start_page, end_page) {
                if mapper.translate_page(page).is_err() {
                    let frame = frame_allocator
                        .allocate_frame()
                        .ok_or("out of physical frames")?;
                    unsafe {
                        mapper
                            .map_to(page, frame, user_flags, frame_allocator)
                            .map_err(|_| "failed to map ELF page")?
                            .flush();
                    }
                }
            }
            Ok(())
        })?;

        unsafe {
            let dest = phdr.p_vaddr as *mut u8;
            write_bytes(dest, 0, phdr.p_memsz as usize);
            copy_nonoverlapping(
                data.as_ptr().add(phdr.p_offset as usize),
                dest,
                phdr.p_filesz as usize,
            );
        }

        serial_println!(
            "[ELF] Loaded PT_LOAD: vaddr={:#x}, filesz={}, memsz={}",
            phdr.p_vaddr,
            phdr.p_filesz,
            phdr.p_memsz
        );
    }

    usermode::enter_at(ehdr.e_entry);
    Ok(())
}
