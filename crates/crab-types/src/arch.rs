//! Architecture-specific types and constants
//!
//! Provides abstractions for different CPU architectures supported
//! by the VMM, including register definitions and boot protocols.

use core::fmt;

/// Supported CPU architectures
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Architecture {
    /// x86_64 (Intel/AMD 64-bit)
    X86_64,
    /// AArch64 (ARM 64-bit)
    AArch64,
}

/// Architecture-specific register definitions
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchRegister {
    /// x86_64 registers
    X86_64(X86_64Register),
    /// AArch64 registers
    AArch64(AArch64Register),
}

/// x86_64 register enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum X86_64Register {
    // General purpose registers
    RAX,
    RBX,
    RCX,
    RDX,
    RSI,
    RDI,
    RSP,
    RBP,
    R8,
    R9,
    R10,
    R11,
    R12,
    R13,
    R14,
    R15,

    // Instruction pointer
    RIP,

    // Flags register
    RFLAGS,

    // Segment registers
    CS,
    DS,
    ES,
    FS,
    GS,
    SS,

    // Control registers
    CR0,
    CR2,
    CR3,
    CR4,
    CR8,

    // Debug registers
    DR0,
    DR1,
    DR2,
    DR3,
    DR6,
    DR7,

    // Model-specific registers
    EFER,
    STAR,
    LSTAR,
    CSTAR,
    SFMASK,
    KERNEL_GS_BASE,
}

/// AArch64 register enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AArch64Register {
    // General purpose registers X0-X30
    X0,
    X1,
    X2,
    X3,
    X4,
    X5,
    X6,
    X7,
    X8,
    X9,
    X10,
    X11,
    X12,
    X13,
    X14,
    X15,
    X16,
    X17,
    X18,
    X19,
    X20,
    X21,
    X22,
    X23,
    X24,
    X25,
    X26,
    X27,
    X28,
    X29,
    X30,

    // Stack pointer
    SP,

    // Program counter
    PC,

    // Processor state
    PSTATE,

    // Exception link registers
    ELR_EL1,
    ELR_EL2,

    // Stack pointer registers
    SP_EL0,
    SP_EL1,
    SP_EL2,

    // System control registers
    SCTLR_EL1,
    TCR_EL1,
    TTBR0_EL1,
    TTBR1_EL1,
    MAIR_EL1,
    VBAR_EL1,
}

/// Boot protocol types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BootProtocol {
    /// x86_64 PVH (Paravirtualized Hardware)
    Pvh,
    /// Linux boot protocol
    LinuxBoot,
    /// Direct kernel boot (ARM64)
    DirectBoot,
}

/// Architecture-specific boot parameters
#[derive(Debug, Clone)]
pub enum BootParams {
    /// x86_64 PVH boot parameters
    Pvh {
        /// Entry point address
        entry_point: u64,
        /// Boot info structure address
        boot_info_addr: u64,
        /// Initial stack pointer
        stack_pointer: u64,
    },
    /// AArch64 direct boot parameters
    DirectBoot {
        /// Kernel entry point
        entry_point: u64,
        /// Device tree blob address
        dtb_addr: u64,
        /// Initial processor state
        pstate: u64,
    },
}

/// Memory layout configuration per architecture
#[derive(Debug, Clone)]
pub struct ArchMemoryLayout {
    /// Architecture type
    pub arch: Architecture,
    /// Kernel load address
    pub kernel_load_addr: u64,
    /// Initrd load address
    pub initrd_load_addr: u64,
    /// Boot info/DTB address
    pub boot_info_addr: u64,
    /// Initial stack address
    pub stack_addr: u64,
    /// Stack size
    pub stack_size: u64,
}

/// CPU feature flags
#[derive(Debug, Clone, Copy)]
pub struct CpuFeatures {
    /// Long mode support (x86_64)
    pub long_mode: bool,
    /// Virtualization extensions
    pub virtualization: bool,
    /// Hardware accelerated crypto
    pub aes: bool,
    /// Advanced vector extensions
    pub vector_extensions: bool,
}

impl Architecture {
    /// Get the current host architecture
    #[cfg(target_arch = "x86_64")]
    pub fn current() -> Self {
        Architecture::X86_64
    }

    #[cfg(target_arch = "aarch64")]
    pub fn current() -> Self {
        Architecture::AArch64
    }

    /// Get the default boot protocol for this architecture
    pub fn default_boot_protocol(&self) -> BootProtocol {
        match self {
            Architecture::X86_64 => BootProtocol::Pvh,
            Architecture::AArch64 => BootProtocol::DirectBoot,
        }
    }

    /// Get the default memory layout for this architecture
    pub fn default_memory_layout(&self) -> ArchMemoryLayout {
        match self {
            Architecture::X86_64 => ArchMemoryLayout {
                arch: *self,
                kernel_load_addr: crate::constants::boot::KERNEL_OFFSET_X86,
                initrd_load_addr: 0x02000000, // 32MB
                boot_info_addr: crate::constants::boot::PVH_INFO_ADDR,
                stack_addr: 0x00080000, // 512KB
                stack_size: crate::constants::boot::INITIAL_STACK_SIZE,
            },
            Architecture::AArch64 => ArchMemoryLayout {
                arch: *self,
                kernel_load_addr: crate::constants::boot::KERNEL_OFFSET_ARM64,
                initrd_load_addr: 0x03000000, // 48MB
                boot_info_addr: 0x40000000,   // 1GB (DTB location)
                stack_addr: 0x00100000,       // 1MB
                stack_size: crate::constants::boot::INITIAL_STACK_SIZE,
            },
        }
    }

    /// Get page size for this architecture
    pub fn page_size(&self) -> u64 {
        match self {
            Architecture::X86_64 => crate::constants::arch::x86_64::PAGE_SIZE,
            Architecture::AArch64 => crate::constants::arch::aarch64::PAGE_SIZE,
        }
    }

    /// Check if address is properly aligned for this architecture
    pub fn is_aligned(&self, addr: u64, alignment: u64) -> bool {
        addr % alignment == 0
    }
}

impl X86_64Register {
    /// Check if this is a general-purpose register
    pub fn is_general_purpose(&self) -> bool {
        matches!(
            self,
            X86_64Register::RAX
                | X86_64Register::RBX
                | X86_64Register::RCX
                | X86_64Register::RDX
                | X86_64Register::RSI
                | X86_64Register::RDI
                | X86_64Register::RSP
                | X86_64Register::RBP
                | X86_64Register::R8
                | X86_64Register::R9
                | X86_64Register::R10
                | X86_64Register::R11
                | X86_64Register::R12
                | X86_64Register::R13
                | X86_64Register::R14
                | X86_64Register::R15
        )
    }

    /// Check if this is a control register
    pub fn is_control_register(&self) -> bool {
        matches!(
            self,
            X86_64Register::CR0
                | X86_64Register::CR2
                | X86_64Register::CR3
                | X86_64Register::CR4
                | X86_64Register::CR8
        )
    }
}

impl AArch64Register {
    /// Check if this is a general-purpose register
    pub fn is_general_purpose(&self) -> bool {
        matches!(
            self,
            AArch64Register::X0
                | AArch64Register::X1
                | AArch64Register::X2
                | AArch64Register::X3
                | AArch64Register::X4
                | AArch64Register::X5
                | AArch64Register::X6
                | AArch64Register::X7
                | AArch64Register::X8
                | AArch64Register::X9
                | AArch64Register::X10
                | AArch64Register::X11
                | AArch64Register::X12
                | AArch64Register::X13
                | AArch64Register::X14
                | AArch64Register::X15
                | AArch64Register::X16
                | AArch64Register::X17
                | AArch64Register::X18
                | AArch64Register::X19
                | AArch64Register::X20
                | AArch64Register::X21
                | AArch64Register::X22
                | AArch64Register::X23
                | AArch64Register::X24
                | AArch64Register::X25
                | AArch64Register::X26
                | AArch64Register::X27
                | AArch64Register::X28
                | AArch64Register::X29
                | AArch64Register::X30
        )
    }

    /// Check if this is a system register
    pub fn is_system_register(&self) -> bool {
        matches!(
            self,
            AArch64Register::SCTLR_EL1
                | AArch64Register::TCR_EL1
                | AArch64Register::TTBR0_EL1
                | AArch64Register::TTBR1_EL1
                | AArch64Register::MAIR_EL1
                | AArch64Register::VBAR_EL1
        )
    }
}

impl fmt::Display for Architecture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Architecture::X86_64 => write!(f, "x86_64"),
            Architecture::AArch64 => write!(f, "aarch64"),
        }
    }
}

impl fmt::Display for BootProtocol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BootProtocol::Pvh => write!(f, "PVH"),
            BootProtocol::LinuxBoot => write!(f, "Linux Boot"),
            BootProtocol::DirectBoot => write!(f, "Direct Boot"),
        }
    }
}

/// Convert generic CpuRegister to architecture-specific register
impl From<crate::traits::CpuRegister> for ArchRegister {
    fn from(reg: crate::traits::CpuRegister) -> Self {
        match Architecture::current() {
            Architecture::X86_64 => {
                let x86_reg = match reg {
                    crate::traits::CpuRegister::InstructionPointer => X86_64Register::RIP,
                    crate::traits::CpuRegister::StackPointer => X86_64Register::RSP,
                    crate::traits::CpuRegister::GeneralPurpose(0) => X86_64Register::RAX,
                    crate::traits::CpuRegister::GeneralPurpose(1) => X86_64Register::RBX,
                    crate::traits::CpuRegister::GeneralPurpose(2) => X86_64Register::RCX,
                    crate::traits::CpuRegister::GeneralPurpose(3) => X86_64Register::RDX,
                    crate::traits::CpuRegister::GeneralPurpose(_) => X86_64Register::RAX, // fallback
                };
                ArchRegister::X86_64(x86_reg)
            }
            Architecture::AArch64 => {
                let arm_reg = match reg {
                    crate::traits::CpuRegister::InstructionPointer => AArch64Register::PC,
                    crate::traits::CpuRegister::StackPointer => AArch64Register::SP,
                    crate::traits::CpuRegister::GeneralPurpose(0) => AArch64Register::X0,
                    crate::traits::CpuRegister::GeneralPurpose(1) => AArch64Register::X1,
                    crate::traits::CpuRegister::GeneralPurpose(2) => AArch64Register::X2,
                    crate::traits::CpuRegister::GeneralPurpose(3) => AArch64Register::X3,
                    crate::traits::CpuRegister::GeneralPurpose(n) => {
                        if n <= 30 {
                            // Map register number to specific register
                            match n {
                                0 => AArch64Register::X0,
                                1 => AArch64Register::X1,
                                2 => AArch64Register::X2,
                                3 => AArch64Register::X3,
                                4 => AArch64Register::X4,
                                5 => AArch64Register::X5,
                                6 => AArch64Register::X6,
                                7 => AArch64Register::X7,
                                8 => AArch64Register::X8,
                                9 => AArch64Register::X9,
                                10 => AArch64Register::X10,
                                11 => AArch64Register::X11,
                                12 => AArch64Register::X12,
                                13 => AArch64Register::X13,
                                14 => AArch64Register::X14,
                                15 => AArch64Register::X15,
                                16 => AArch64Register::X16,
                                17 => AArch64Register::X17,
                                18 => AArch64Register::X18,
                                19 => AArch64Register::X19,
                                20 => AArch64Register::X20,
                                21 => AArch64Register::X21,
                                22 => AArch64Register::X22,
                                23 => AArch64Register::X23,
                                24 => AArch64Register::X24,
                                25 => AArch64Register::X25,
                                26 => AArch64Register::X26,
                                27 => AArch64Register::X27,
                                28 => AArch64Register::X28,
                                29 => AArch64Register::X29,
                                30 => AArch64Register::X30,
                                _ => AArch64Register::X0, // fallback
                            }
                        } else {
                            AArch64Register::X0 // fallback
                        }
                    }
                };
                ArchRegister::AArch64(arm_reg)
            }
        }
    }
}
