use std::path::PathBuf;

fn main() {
    let kernel_path = PathBuf::from(
        std::env::args()
            .nth(1)
            .expect("Usage: nexus-image <kernel-elf> <output-img>"),
    );
    let output_path = PathBuf::from(
        std::env::args()
            .nth(2)
            .expect("Usage: nexus-image <kernel-elf> <output-img>"),
    );

    bootloader::UefiBoot::new(&kernel_path)
        .create_disk_image(&output_path)
        .expect("Failed to create UEFI disk image");

    println!("Created UEFI disk image: {}", output_path.display());
}
