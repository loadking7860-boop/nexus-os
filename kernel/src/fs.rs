use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use spin::Mutex;

struct RamFs {
    files: BTreeMap<String, String>,
}

static FS: Mutex<Option<RamFs>> = Mutex::new(None);

pub fn init() {
    let mut files = BTreeMap::new();
    files.insert(
        "README.txt".to_string(),
        "Welcome to NEXUS OS RAMFS.\nUse 'write <file> <text>' to create files.".to_string(),
    );
    files.insert(
        "version.txt".to_string(),
        "NEXUS OS v0.4.0 (x86_64 UEFI, no_std Rust)".to_string(),
    );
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

pub fn read(name: &str) -> Option<String> {
    x86_64::instructions::interrupts::without_interrupts(|| {
        let guard = FS.lock();
        guard.as_ref().and_then(|fs| fs.files.get(name).cloned())
    })
}

pub fn write(name: &str, content: &str) {
    x86_64::instructions::interrupts::without_interrupts(|| {
        let mut guard = FS.lock();
        if let Some(fs) = guard.as_mut() {
            fs.files.insert(name.to_string(), content.to_string());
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
