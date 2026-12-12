const PAGE_SIZE: usize = 4096;

struct FrameAllocator {
    total_frames: usize,
    used_frames: usize,
    bitmap: Vec<u64>,
}

impl FrameAllocator {
    fn new(total_frames: usize) -> Self {
        let words = (total_frames + 63) / 64;
        Self {
            total_frames,
            used_frames: 0,
            bitmap: vec![0; words],
        }
    }

    fn is_used(&self, frame: usize) -> bool {
        if frame >= self.total_frames {
            return true;
        }
        (self.bitmap[frame / 64] & (1u64 << (frame % 64))) != 0
    }

    fn reserve_range(&mut self, start: usize, count: usize) {
        let end = (start + count).min(self.total_frames);
        for frame in start..end {
            if !self.is_used(frame) {
                self.bitmap[frame / 64] |= 1u64 << (frame % 64);
                self.used_frames += 1;
            }
        }
    }

    fn allocate(&mut self) -> Option<usize> {
        for (word_idx, word) in self.bitmap.iter_mut().enumerate() {
            if *word != u64::MAX {
                let bit = (!*word).trailing_zeros() as usize;
                let frame = word_idx * 64 + bit;
                if frame >= self.total_frames {
                    return None;
                }
                *word |= 1u64 << bit;
                self.used_frames += 1;
                return Some(frame);
            }
        }
        None
    }

    fn deallocate(&mut self, frame: usize) -> Result<(), &'static str> {
        if frame >= self.total_frames {
            return Err("frame out of bounds");
        }
        if !self.is_used(frame) {
            return Err("double free detected");
        }
        self.bitmap[frame / 64] &= !(1u64 << (frame % 64));
        self.used_frames -= 1;
        Ok(())
    }

    fn free_frames(&self) -> usize {
        self.total_frames - self.used_frames
    }
}

fn main() {
    let mut alloc = FrameAllocator::new(256); // Simulates 1 MiB of RAM
    alloc.reserve_range(0, 16); // Reserve first 64 KiB (firmware/kernel)

    println!("=== NEXUS Physical Frame Allocator Simulator ===");
    println!("Total: {} frames ({} KiB)", alloc.total_frames, (alloc.total_frames * PAGE_SIZE) / 1024);
    println!("Free after reserve: {} frames", alloc.free_frames());

    let f1 = alloc.allocate().unwrap();
    let f2 = alloc.allocate().unwrap();
    println!("Allocated frame #{} -> phys {:#010x}", f1, f1 * PAGE_SIZE);
    println!("Allocated frame #{} -> phys {:#010x}", f2, f2 * PAGE_SIZE);

    alloc.deallocate(f1).unwrap();
    println!("Freed frame #{}, free now: {}", f1, alloc.free_frames());

    let f3 = alloc.allocate().unwrap();
    println!("Re-allocated frame #{} -> phys {:#010x}", f3, f3 * PAGE_SIZE);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_alloc_and_reuse() {
        let mut alloc = FrameAllocator::new(128);
        assert_eq!(alloc.allocate(), Some(0));
        assert_eq!(alloc.allocate(), Some(1));
        assert_eq!(alloc.deallocate(0), Ok(()));
        assert_eq!(alloc.allocate(), Some(0));
    }

    #[test]
    fn test_double_free_rejected() {
        let mut alloc = FrameAllocator::new(16);
        assert_eq!(alloc.deallocate(0), Err("double free detected"));
    }

    #[test]
    fn test_reserve_and_exhaustion() {
        let mut alloc = FrameAllocator::new(4);
        alloc.reserve_range(0, 2);
        assert_eq!(alloc.allocate(), Some(2));
        assert_eq!(alloc.allocate(), Some(3));
        assert_eq!(alloc.allocate(), None);
    }
}
