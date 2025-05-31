//! Error types for the Crab VMM
//! 
//! Defines all error conditions that can occur across VMM components.
//! Maintains no_std compatibility and provides clear error semantics.

use thiserror::Error;

extern crate alloc;
use alloc::string::String;

/// Main error type for the Crab VMM
#[derive(Debug, Error)]
pub enum CrabError {
    /// Hypervisor-specific error
    #[error(transparent)]
    Hypervisor(#[from] HypervisorError),
    /// Memory management error
    #[error(transparent)]
    Memory(#[from] MemoryError),
    /// Device operation error
    #[error(transparent)]
    Device(#[from] DeviceError),
    /// Kernel loading error
    #[error(transparent)]
    Loader(#[from] LoaderError),
    /// Configuration validation error
    #[error(transparent)]
    Configuration(#[from] ConfigurationError),
    /// Runtime orchestration error
    #[error(transparent)]
    Runtime(#[from] RuntimeError),
    /// I/O operation error
    #[error(transparent)]
    Io(#[from] IoError),
    /// Memory error wrapper
    #[error("Memory error: {0}")]
    MemoryError(String),
    /// Invalid configuration
    #[error("Invalid configuration: {0}")]
    InvalidConfiguration(String),
    /// VM not running
    #[error("VM is not running")]
    VmNotRunning,
    /// VM already running
    #[error("VM is already running")]
    VmAlreadyRunning,
    /// Invalid VM state
    #[error("Invalid VM state: {0}")]
    InvalidVmState(String),
}

/// Hypervisor operation errors
#[derive(Debug, Error)]
pub enum HypervisorError {
    /// Hypervisor not available on this system
    #[error("Hypervisor not available")]
    NotAvailable,
    /// VM creation failed
    #[error("VM creation failed: {0}")]
    VmCreationFailed(String),
    /// vCPU creation failed
    #[error("vCPU creation failed: {0}")]
    VcpuCreationFailed(String),
    /// Register access failed
    #[error("Register access failed: {0}")]
    RegisterAccessFailed(String),
    /// Memory mapping failed
    #[error("Memory mapping failed: {0}")]
    MemoryMappingFailed(String),
    /// VM execution failed
    #[error("Execution failed: {0}")]
    ExecutionFailed(String),
}

/// Memory management errors
#[derive(Debug, Error)]
pub enum MemoryError {
    /// Invalid guest address
    #[error("Invalid address: {0:#x}")]
    InvalidAddress(u64),
    /// Address out of bounds
    #[error("Out of bounds: {addr:#x}+{size:#x} > {limit:#x}")]
    OutOfBounds { addr: u64, size: u64, limit: u64 },
    /// Memory allocation failed
    #[error("Allocation failed: {0} bytes")]
    AllocationFailed(u64),
    /// Memory mapping failed
    #[error("Mapping failed: {0}")]
    MappingFailed(String),
    /// Invalid alignment
    #[error("Invalid alignment: {addr:#x}, required: {required:#x}")]
    InvalidAlignment { addr: u64, required: u64 },
}

/// Device operation errors
#[derive(Debug, Error)]
pub enum DeviceError {
    /// Device initialization failed
    #[error("Initialization failed: {0}")]
    InitializationFailed(String),
    /// Invalid MMIO access
    #[error("Invalid MMIO access: offset={offset:#x}, size={size}")]
    InvalidMmioAccess { offset: u64, size: u8 },
    /// Device not found
    #[error("Device not found: {0}")]
    NotFound(u32),
    /// Device configuration error
    #[error("Configuration error: {0}")]
    ConfigurationError(String),
    /// I/O operation failed
    #[error("I/O failed: {0}")]
    IoFailed(String),
}

/// Kernel loading errors
#[derive(Debug, Error)]
pub enum LoaderError {
    /// File not found
    #[error("File not found: {0}")]
    FileNotFound(String),
    /// Invalid kernel format
    #[error("Invalid format: {0}")]
    InvalidFormat(String),
    /// Kernel too large for memory
    #[error("Kernel too large: {size} bytes, available: {available} bytes")]
    TooLarge { size: u64, available: u64 },
    /// Entry point invalid
    #[error("Invalid entry point: {0:#x}")]
    InvalidEntryPoint(u64),
    /// Boot configuration error
    #[error("Boot config error: {0}")]
    BootConfigError(String),
}

/// Configuration validation errors
#[derive(Debug, Error)]
pub enum ConfigurationError {
    /// Invalid memory size
    #[error("Invalid memory size: {0}")]
    InvalidMemorySize(u64),
    /// Invalid CPU count
    #[error("Invalid CPU count: {0}")]
    InvalidCpuCount(u32),
    /// Missing required field
    #[error("Missing field: {0}")]
    MissingField(String),
    /// Invalid device specification
    #[error("Invalid device spec: {0}")]
    InvalidDeviceSpec(String),
}

/// Runtime orchestration errors
#[derive(Debug, Error)]
pub enum RuntimeError {
    /// VM lifecycle error
    #[error("Lifecycle error: {0}")]
    LifecycleError(String),
    /// Thread management error
    #[error("Thread error: {0}")]
    ThreadError(String),
    /// Resource cleanup failed
    #[error("Cleanup failed: {0}")]
    CleanupFailed(String),
    /// Synchronization error
    #[error("Synchronization error: {0}")]
    SyncError(String),
}

/// I/O operation errors
#[derive(Debug, Error)]
pub enum IoError {
    /// File operation failed
    #[error("File operation: {0}")]
    FileOperation(String),
    /// Network operation failed
    #[error("Network operation: {0}")]
    NetworkOperation(String),
    /// Permission denied
    #[error("Permission denied: {0}")]
    PermissionDenied(String),
    /// Resource temporarily unavailable
    #[error("Operation would block")]
    WouldBlock,
}