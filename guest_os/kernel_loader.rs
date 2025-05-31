//! Linux kernel loader for CrabVMM guest execution
//! Handles loading and setting up ARM64 Linux kernels for VM execution

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use crate::hvf::memory_setup::{allocate_guest_memory, MemoryRegion};

/// ARM64 Linux kernel boot protocol constants
pub const KERNEL_LOAD_ADDR: u64 = 0x80080000;  // Standard ARM64 kernel load address
pub const DTB_LOAD_ADDR: u64 = 0x88000000;     // Device Tree Blob address
pub const INITRD_LOAD_ADDR: u64 = 0x90000000;  // Initial ramdisk address
pub const CMDLINE_ADDR: u64 = 0x85000000;      // Kernel command line address

/// ARM64 Linux boot header structure (first 64 bytes of Image)
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Arm64BootHeader {
    pub code0: u32,          // Executable code
    pub code1: u32,          // Executable code
    pub text_offset: u64,    // Image load offset from start of RAM
    pub image_size: u64,     // Effective size of kernel image
    pub flags: u64,          // Kernel flags
    pub res2: u64,           // Reserved
    pub res3: u64,           // Reserved
    pub res4: u64,           // Reserved
    pub magic: u32,          // Magic number "ARM\x64"
    pub res5: u32,           // Reserved
}

impl Arm64BootHeader {
    const MAGIC: u32 = 0x644d5241; // "ARM\x64" in little endian

    pub fn is_valid(&self) -> bool {
        self.magic == Self::MAGIC
    }
}

/// Linux kernel image with associated boot components
pub struct KernelImage {
    pub kernel_data: Vec<u8>,
    pub kernel_size: usize,
    pub load_addr: u64,
    pub entry_point: u64,
    pub boot_header: Arm64BootHeader,
}

/// Device Tree Blob for describing hardware to the kernel
pub struct DeviceTree {
    pub dtb_data: Vec<u8>,
    pub load_addr: u64,
}

/// Initial RAM disk containing the root filesystem
pub struct InitRamDisk {
    pub initrd_data: Vec<u8>,
    pub load_addr: u64,
    pub size: usize,
}

/// Complete guest OS boot configuration
pub struct GuestBootConfig {
    pub kernel: KernelImage,
    pub dtb: Option<DeviceTree>,
    pub initrd: Option<InitRamDisk>,
    pub cmdline: String,
    pub guest_ram_size: usize,
}

impl KernelImage {
    /// Load ARM64 Linux kernel from file
    pub fn load_from_file<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn std::error::Error>> {
        let mut file = File::open(path)?;
        let mut kernel_data = Vec::new();
        file.read_to_end(&mut kernel_data)?;

        if kernel_data.len() < 64 {
            return Err("Kernel image too small".into());
        }

        // Parse ARM64 boot header
        let header_bytes = &kernel_data[0..64];
        let boot_header: Arm64BootHeader = unsafe {
            std::ptr::read(header_bytes.as_ptr() as *const Arm64BootHeader)
        };

        if !boot_header.is_valid() {
            return Err("Invalid ARM64 kernel image".into());
        }

        let load_addr = KERNEL_LOAD_ADDR +
