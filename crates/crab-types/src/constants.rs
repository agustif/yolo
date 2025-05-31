//! VMM-wide constants and definitions
//!
//! Contains shared constants used across multiple VMM components.
//! Organized by functional area for easy maintenance.

/// Default memory layout constants
pub mod memory {
    /// Default VM memory size (512MB)
    pub const DEFAULT_VM_MEMORY_SIZE: u64 = 512 * 1024 * 1024;

    /// Minimum VM memory size (64MB)
    pub const MIN_VM_MEMORY_SIZE: u64 = 64 * 1024 * 1024;

    /// Maximum VM memory size (4GB)
    pub const MAX_VM_MEMORY_SIZE: u64 = 4 * 1024 * 1024 * 1024;

    /// Guest memory starts at physical address 0
    pub const GUEST_PHYS_MEM_START: u64 = 0x0;

    /// Page size for memory alignment (4KB)
    pub const PAGE_SIZE: u64 = 4096;

    /// Apple Silicon required alignment (16KB)
    pub const APPLE_SILICON_ALIGNMENT: u64 = 16 * 1024;
}

/// Device MMIO layout constants
pub mod mmio {
    /// Base address for device MMIO regions
    pub const MMIO_BASE: u64 = 0x1000_0000;

    /// Size of each MMIO region (4KB)
    pub const MMIO_REGION_SIZE: u64 = 0x1000;

    /// VirtIO block device MMIO base
    pub const VIRTIO_BLK_BASE: u64 = MMIO_BASE;

    /// VirtIO network device MMIO base
    pub const VIRTIO_NET_BASE: u64 = MMIO_BASE + MMIO_REGION_SIZE;

    /// VirtIO RNG device MMIO base
    pub const VIRTIO_RNG_BASE: u64 = MMIO_BASE + (2 * MMIO_REGION_SIZE);

    /// VirtIO console device MMIO base
    pub const VIRTIO_CONSOLE_BASE: u64 = MMIO_BASE + (3 * MMIO_REGION_SIZE);

    /// UART MMIO base
    pub const UART_BASE: u64 = MMIO_BASE + (4 * MMIO_REGION_SIZE);
}

/// VirtIO device constants
pub mod virtio {
    /// VirtIO device IDs
    pub const VIRTIO_ID_NET: u32 = 1;
    pub const VIRTIO_ID_BLK: u32 = 2;
    pub const VIRTIO_ID_CONSOLE: u32 = 3;
    pub const VIRTIO_ID_RNG: u32 = 4;

    /// VirtIO MMIO magic value
    pub const VIRTIO_MMIO_MAGIC: u32 = 0x74726976;

    /// VirtIO MMIO version
    pub const VIRTIO_MMIO_VERSION: u32 = 0x2;

    /// VirtIO queue alignment
    pub const VIRTIO_QUEUE_ALIGN: u64 = 4096;

    /// Maximum queue size
    pub const VIRTIO_QUEUE_MAX_SIZE: u16 = 1024;

    /// VirtIO MMIO Register Offsets
    pub const VIRTIO_MMIO_MAGIC_VALUE: u64 = 0x000;
    pub const VIRTIO_MMIO_VERSION_REG: u64 = 0x004;
    pub const VIRTIO_MMIO_DEVICE_ID: u64 = 0x008;
    pub const VIRTIO_MMIO_VENDOR_ID: u64 = 0x00c;
    pub const VIRTIO_MMIO_DEVICE_FEATURES: u64 = 0x010;
    pub const VIRTIO_MMIO_DEVICE_FEATURES_SEL: u64 = 0x014;
    pub const VIRTIO_MMIO_DRIVER_FEATURES: u64 = 0x020;
    pub const VIRTIO_MMIO_DRIVER_FEATURES_SEL: u64 = 0x024;
    pub const VIRTIO_MMIO_QUEUE_SEL: u64 = 0x030;
    pub const VIRTIO_MMIO_QUEUE_NUM_MAX: u64 = 0x034;
    pub const VIRTIO_MMIO_QUEUE_NUM: u64 = 0x038;
    pub const VIRTIO_MMIO_QUEUE_ALIGN: u64 = 0x03c;
    pub const VIRTIO_MMIO_QUEUE_PFN: u64 = 0x040;
    pub const VIRTIO_MMIO_QUEUE_READY: u64 = 0x044;
    pub const VIRTIO_MMIO_QUEUE_NOTIFY: u64 = 0x050;
    pub const VIRTIO_MMIO_INTERRUPT_STATUS: u64 = 0x060;
    pub const VIRTIO_MMIO_INTERRUPT_ACK: u64 = 0x064;
    pub const VIRTIO_MMIO_STATUS: u64 = 0x070;
    pub const VIRTIO_MMIO_QUEUE_DESC_LOW: u64 = 0x080;
    pub const VIRTIO_MMIO_QUEUE_DESC_HIGH: u64 = 0x084;
    pub const VIRTIO_MMIO_QUEUE_AVAIL_LOW: u64 = 0x090;
    pub const VIRTIO_MMIO_QUEUE_AVAIL_HIGH: u64 = 0x094;
    pub const VIRTIO_MMIO_QUEUE_USED_LOW: u64 = 0x0a0;
    pub const VIRTIO_MMIO_QUEUE_USED_HIGH: u64 = 0x0a4;
    pub const VIRTIO_MMIO_CONFIG_GENERATION: u64 = 0x0fc;
    pub const VIRTIO_MMIO_CONFIG: u64 = 0x100;

    /// VirtIO descriptor flags
    pub const VIRTIO_DESC_F_NEXT: u16 = 1;
    pub const VIRTIO_DESC_F_WRITE: u16 = 2;
    pub const VIRTIO_DESC_F_INDIRECT: u16 = 4;

    /// VirtIO block device status codes
    pub const VIRTIO_BLK_S_OK: u8 = 0;
    pub const VIRTIO_BLK_S_IOERR: u8 = 1;
    pub const VIRTIO_BLK_S_UNSUPP: u8 = 2;

    /// VirtIO Block Device Request Types
    pub mod block_request_type {
        pub const VIRTIO_BLK_T_IN: u32 = 0; // Read
        pub const VIRTIO_BLK_T_OUT: u32 = 1; // Write
        pub const VIRTIO_BLK_T_FLUSH: u32 = 4; // Flush
        pub const VIRTIO_BLK_T_GET_ID: u32 = 8; // Get device ID
        pub const VIRTIO_BLK_T_DISCARD: u32 = 11; // Discard
        pub const VIRTIO_BLK_T_WRITE_ZEROES: u32 = 13; // Write zeroes
    }
}

/// Boot and kernel loading constants
pub mod boot {
    /// Kernel load offset for x86_64 PVH
    pub const KERNEL_OFFSET_X86: u64 = 0x100000;

    /// Kernel load offset for ARM64
    pub const KERNEL_OFFSET_ARM64: u64 = 0x80000;

    /// PVH boot info structure address
    pub const PVH_INFO_ADDR: u64 = 0x6000;

    /// Initial stack size (64KB)
    pub const INITIAL_STACK_SIZE: u64 = 64 * 1024;

    /// Boot command line maximum length
    pub const MAX_CMDLINE_LENGTH: usize = 4096;
}

/// CPU and vCPU constants
pub mod cpu {
    /// Default number of vCPUs
    pub const DEFAULT_VCPU_COUNT: u32 = 1;

    /// Maximum supported vCPUs
    pub const MAX_VCPU_COUNT: u32 = 64;

    /// vCPU thread stack size (2MB)
    pub const VCPU_THREAD_STACK_SIZE: usize = 2 * 1024 * 1024;
}

/// Interrupt vector constants
pub mod interrupts {
    /// VirtIO device interrupt base
    pub const VIRTIO_IRQ_BASE: u32 = 32;

    /// VirtIO block device IRQ
    pub const VIRTIO_BLK_IRQ: u32 = VIRTIO_IRQ_BASE + 0;

    /// VirtIO network device IRQ
    pub const VIRTIO_NET_IRQ: u32 = VIRTIO_IRQ_BASE + 1;

    /// VirtIO RNG device IRQ
    pub const VIRTIO_RNG_IRQ: u32 = VIRTIO_IRQ_BASE + 2;

    /// VirtIO console device IRQ
    pub const VIRTIO_CONSOLE_IRQ: u32 = VIRTIO_IRQ_BASE + 3;

    /// UART IRQ
    pub const UART_IRQ: u32 = VIRTIO_IRQ_BASE + 4;
}

/// Performance and timing constants
pub mod perf {
    /// Target boot time to userspace (milliseconds)
    pub const TARGET_BOOT_TIME_MS: u64 = 100;

    /// Maximum acceptable VM exits per second
    pub const MAX_VM_EXITS_PER_SEC: u64 = 1000;

    /// I/O timeout (milliseconds)
    pub const IO_TIMEOUT_MS: u64 = 5000;

    /// vCPU poll timeout (microseconds)
    pub const VCPU_POLL_TIMEOUT_US: u64 = 1000;
}

/// File and I/O constants
pub mod io {
    /// Default disk block size
    pub const DEFAULT_BLOCK_SIZE: u64 = 512;

    /// Maximum I/O request size (64KB)
    pub const MAX_IO_SIZE: u64 = 64 * 1024;

    /// Network MTU size
    pub const DEFAULT_NET_MTU: u16 = 1500;

    /// Maximum number of virtqueue descriptors
    pub const MAX_VIRTQ_DESC: u16 = 256;
}

/// Architecture-specific constants
pub mod arch {
    /// x86_64 specific constants
    pub mod x86_64 {
        /// Page size
        pub const PAGE_SIZE: u64 = 4096;

        /// Long mode CS selector
        pub const LONG_MODE_CS: u16 = 0x08;

        /// Long mode DS selector
        pub const LONG_MODE_DS: u16 = 0x10;
    }

    /// ARM64 specific constants
    pub mod aarch64 {
        /// Page size
        pub const PAGE_SIZE: u64 = 4096;

        /// Exception level 1 (kernel mode)
        pub const EL1: u64 = 0x04;

        /// DAIF mask (interrupts disabled)
        pub const DAIF_MASK: u64 = 0x3c0;
    }
}
