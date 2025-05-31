//! Core trait definitions for VMM component abstractions
//!
//! Defines the interfaces that concrete implementations must satisfy.
//! These traits enable clean separation of concerns and testability.

use crate::errors::*;
extern crate alloc;

/// Guest physical address type
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct GuestAddress(pub u64);

impl GuestAddress {
    pub fn raw_value(&self) -> u64 {
        self.0
    }

    pub fn checked_add(&self, offset: u64) -> Option<GuestAddress> {
        self.0.checked_add(offset).map(GuestAddress)
    }

    pub fn checked_sub(&self, offset: u64) -> Option<GuestAddress> {
        self.0.checked_sub(offset).map(GuestAddress)
    }
}

/// Virtual CPU identifier
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VcpuId(pub u32);

/// VM exit reasons that the hypervisor reports
#[derive(Debug, Clone)]
pub enum VmExit {
    /// Memory access to unmapped region (MMIO)
    MemoryAccess {
        gpa: GuestAddress,
        is_write: bool,
        data_size: u8,
        data: Option<u64>,
    },
    /// Guest executed HLT instruction
    Halt,
    /// External interrupt injection needed
    Interrupt { vector: u32 },
    /// Guest shutdown request
    Shutdown,
    /// Unknown or unhandled exit reason
    Unknown { code: u32 },
}

/// CPU register abstraction for cross-platform support
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CpuRegister {
    /// Instruction pointer (RIP on x86, PC on ARM)
    InstructionPointer,
    /// Stack pointer (RSP on x86, SP on ARM)
    StackPointer,
    /// General purpose registers
    GeneralPurpose(u8),
}

/// Hypervisor abstraction trait
pub trait Hypervisor: Send + Sync {
    type Vm: VirtualMachine;

    /// Create a new virtual machine
    fn create_vm(&self) -> Result<Self::Vm, HypervisorError>;

    /// Check if hypervisor is available on this system
    fn is_available() -> bool;

    /// Get hypervisor capabilities and version info
    fn capabilities(&self) -> HypervisorCapabilities;
}

/// Virtual machine abstraction trait
pub trait VirtualMachine: Send + Sync {
    type Vcpu: VirtualCpu;

    /// Set the total memory size for this VM
    fn set_memory_size(&self, size_bytes: u64) -> Result<(), HypervisorError>;

    /// Map host memory into guest physical address space
    fn map_memory(
        &self,
        gpa: GuestAddress,
        host_ptr: *mut u8,
        size: u64,
    ) -> Result<(), HypervisorError>;

    /// Unmap memory from guest physical address space
    fn unmap_memory(&self, gpa: GuestAddress, size: u64) -> Result<(), HypervisorError>;

    /// Get access to guest memory for reading/writing
    fn guest_memory(&self) -> &dyn GuestMemory;

    /// Create a virtual CPU
    fn create_vcpu(&self, id: VcpuId) -> Result<Self::Vcpu, HypervisorError>;

    /// Destroy the VM and cleanup resources
    fn destroy(self) -> Result<(), HypervisorError>;
}

/// Virtual CPU abstraction trait
pub trait VirtualCpu: Send {
    /// Set a CPU register value
    fn set_register(&self, reg: CpuRegister, value: u64) -> Result<(), HypervisorError>;

    /// Get a CPU register value
    fn get_register(&self, reg: CpuRegister) -> Result<u64, HypervisorError>;

    /// Run the vCPU until it exits
    fn run(&self) -> Result<VmExit, HypervisorError>;

    /// Get the vCPU ID
    fn id(&self) -> VcpuId;

    /// Inject an interrupt into the vCPU
    fn inject_interrupt(&self, vector: u32) -> Result<(), HypervisorError>;
}

/// Guest memory management abstraction
pub trait GuestMemory: Send + Sync {
    /// Read data from guest memory
    fn read(&self, addr: GuestAddress, data: &mut [u8]) -> Result<(), MemoryError>;

    /// Write data to guest memory
    fn write(&self, addr: GuestAddress, data: &[u8]) -> Result<(), MemoryError>;

    /// Get the base address of the memory region
    fn base_address(&self) -> GuestAddress;

    /// Get the size of the memory region
    fn size(&self) -> u64;

    /// Check if an address range is valid
    fn is_valid_range(&self, addr: GuestAddress, size: u64) -> bool;

    /// Get a raw pointer to guest memory (unsafe)
    ///
    /// # Safety
    /// Caller must ensure the returned pointer is used safely and within bounds
    unsafe fn as_ptr(&self) -> *mut u8;
}

/// Kernel loader abstraction
pub trait KernelLoader: Send + Sync {
    /// Load a kernel into guest memory and return the entry point
    fn load_kernel<M: GuestMemory>(
        &self,
        guest_memory: &M,
        kernel_data: &[u8],
    ) -> Result<GuestAddress, LoaderError>;

    /// Load an initrd into guest memory
    fn load_initrd<M: GuestMemory>(
        &self,
        guest_memory: &M,
        initrd_data: &[u8],
        load_addr: GuestAddress,
    ) -> Result<(), LoaderError>;

    /// Generate boot parameters for the guest
    fn setup_boot_params<M: GuestMemory>(
        &self,
        guest_memory: &M,
        kernel_entry: GuestAddress,
        initrd_addr: Option<GuestAddress>,
        initrd_size: Option<u64>,
        cmdline: &str,
    ) -> Result<(), LoaderError>;
}

/// Trait for requesting device interrupts
pub trait InterruptRequester: Send + Sync {
    /// Request an interrupt for the specified vector
    fn request_interrupt(&self, vector: u32) -> Result<(), CrabError>;
}

/// Device abstraction trait
pub trait Device: Send + Sync {
    /// Get unique device identifier
    fn device_id(&self) -> u32;

    /// Get device type identifier
    fn device_type(&self) -> DeviceType;

    /// Handle MMIO read access
    fn mmio_read(&mut self, offset: u64, data: &mut [u8]) -> Result<(), DeviceError>;

    /// Handle MMIO write access
    fn mmio_write(&mut self, offset: u64, data: &[u8]) -> Result<(), DeviceError>;

    /// Initialize the device
    fn initialize(&mut self) -> Result<(), DeviceError>;

    /// Activate the device and provide necessary resources (like interrupt requester)
    fn activate(
        &mut self,
        guest_memory: &dyn GuestMemory,
        interrupt_requester: &dyn InterruptRequester,
    ) -> Result<(), CrabError>;

    /// Reset the device to initial state
    fn reset(&mut self) -> Result<(), DeviceError>;

    /// Get the MMIO region size required by this device
    fn mmio_size(&self) -> u64;
}

/// Device type enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceType {
    VirtioNet,
    VirtioBlk,
    VirtioRng,
    VirtioConsole,
    Uart,
    Unknown(u32),
}

/// Hypervisor capabilities
#[derive(Debug, Clone)]
pub struct HypervisorCapabilities {
    pub max_vcpus: u32,
    pub max_memory_gb: u64,
    pub supports_64bit: bool,
    pub supports_nested: bool,
}
