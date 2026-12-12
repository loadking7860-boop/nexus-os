use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use spin::Mutex;

const HELLO_ELF: &[u8] =
    include_bytes!("../../userspace/hello/target/x86_64-unknown-none/release/hello");

struct RamFs {
    files: BTreeMap<String, Vec<u8>>,
}

static FS: Mutex<Option<RamFs>> = Mutex::new(None);

pub fn init() {
    let mut files = BTreeMap::new();
    files.insert(
        "README.txt".to_string(),
        b"Welcome to NEXUS OS RAMFS.\nRun 'exec hello.elf' to execute a compiled Ring 3 ELF64 binary."
            .to_vec(),
    );
    files.insert(
        "version.txt".to_string(),
        b"NEXUS OS v0.5.0 (x86_64 UEFI, Ring 3 + ELF64)".to_vec(),
    );
    files.insert("hello.elf".to_string(), HELLO_ELF.to_vec());
    *FS.lock() = Some(RamFs { files });
}

pub fn list() -> Vec<(String, usize)> {
    x86_64::instructions::interrupts::without_interrupts(|| {
        let guard = FS.lock();
        match guard.as_ref() {
            Some(fs) => fs.files.iter().map(|(k, v)| (k.clone(), v.len())).collect(),
            None => Vec::new(),
        }
    })
}

pub fn read_bytes(name: &str) -> Option<Vec<u8>> {
    x86_64::instructions::interrupts::without_interrupts(|| {
        let guard = FS.lock();
        guard.as_ref().and_then(|fs| fs.files.get(name).cloned())
    })
}

pub fn read(name: &str) -> Option<String> {
    read_bytes(name).map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
}

pub fn write(name: &str, content: &str) {
    x86_64::instructions::interrupts::without_interrupts(|| {
        let mut guard = FS.lock();
        if let Some(fs) = guard.as_mut() {
            fs.files.insert(name.to_string(), content.as_bytes().to_vec());
        }
    });
}

pub fn remove(name: &str) -> bool {
    x86_64::instructions::interrupts::without_interrupts(|| {
        let mut guard = FS.lock();
        guard
            .as_mut()
            .map(|fs| fs.files.remove(name).is_some())
            .unwrap_or(false)
    })
}
