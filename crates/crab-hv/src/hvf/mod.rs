//! Apple Hypervisor Framework implementation
//!
//! Provides safe Rust wrappers around Apple's Hypervisor.framework for both
//! x86_64 and ARM64 architectures.

#[cfg(feature = "hvf-ffi")]
pub mod ffi;

// Organized module structure
pub mod traits;
pub mod memory;
pub mod devices;
pub mod arm64;
pub mod runtime;

// Re-export main types
pub use traits::{HvfHypervisor, HvfVm, HvfVcpu};

// Re-export modular components
pub use devices::ConsoleDevice;
pub use runtime::ExitHandler;
pub use arm64::{GUEST_CODE_ARM64, HELLO_STRING, CONSOLE_DEVICE_ADDR, GUEST_CODE_ADDR};
pub use arm64::{setup_simple_execution, setup_basic_cpu_state, cpu_modes, memory_layout};
pub use memory::{setup_simple_vm_memory, MemoryRegion, layout as memory_layout_new};

/// Apple Hypervisor Framework error codes
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HvfErrorCode {
    Success = 0,
    Error = 1,
    Busy = 2,
    BadArgument = 3,
    NoResources = 4,
    NoDevice = 5,
    Unsupported = 6,
}

impl From<i32> for HvfErrorCode {
    fn from(code: i32) -> Self {
        match code {
            0 => HvfErrorCode::Success,
            1 => HvfErrorCode::Error,
            2 => HvfErrorCode::Busy,
            3 => HvfErrorCode::BadArgument,
            4 => HvfErrorCode::NoResources,
            5 => HvfErrorCode::NoDevice,
            6 => HvfErrorCode::Unsupported,
            _ => HvfErrorCode::Error,
        }
    }
}

impl std::fmt::Display for HvfErrorCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HvfErrorCode::Success => write!(f, "Success"),
            HvfErrorCode::Error => write!(f, "General error"),
            HvfErrorCode::Busy => write!(f, "Resource busy"),
            HvfErrorCode::BadArgument => write!(f, "Bad argument"),
            HvfErrorCode::NoResources => write!(f, "No resources"),
            HvfErrorCode::NoDevice => write!(f, "No device"),
            HvfErrorCode::Unsupported => write!(f, "Unsupported operation"),
        }
    }
}

/// Convert HVF error codes to HypervisorError
pub fn hvf_error_to_hypervisor_error(code: i32, operation: &str) -> crab_types::HypervisorError {
    let hvf_code = HvfErrorCode::from(code);
    
    // Log the error for debugging
    log::error!("HVF error in {}: code={} ({})", operation, code, hvf_code);
    
    match hvf_code {
        HvfErrorCode::Success => unreachable!("Success code should not be converted to error"),
        HvfErrorCode::BadArgument => {
            if operation.contains("vCPU") {
                crab_types::HypervisorError::VcpuCreationFailed(
                    format!("{}: Invalid argument (code={})", operation, code)
                )
            } else {
                crab_types::HypervisorError::VmCreationFailed(
                    format!("{}: Invalid argument (code={})", operation, code)
                )
            }
        },
        HvfErrorCode::NoResources => {
            if operation.contains("vCPU") {
                crab_types::HypervisorError::VcpuCreationFailed(
                    format!("{}: Insufficient resources (code={})", operation, code)
                )
            } else {
                crab_types::HypervisorError::VmCreationFailed(
                    format!("{}: Insufficient resources (code={})", operation, code)
                )
            }
        },
        HvfErrorCode::NoDevice => crab_types::HypervisorError::NotAvailable,
        HvfErrorCode::Unsupported => crab_types::HypervisorError::NotAvailable,
        HvfErrorCode::Busy => {
            if operation.contains("vCPU") {
                crab_types::HypervisorError::VcpuCreationFailed(
                    format!("{}: Resource busy (code={})", operation, code)
                )
            } else {
                crab_types::HypervisorError::VmCreationFailed(
                    format!("{}: Resource busy (code={})", operation, code)
                )
            }
        },
        _ => {
            if operation.contains("vCPU") {
                crab_types::HypervisorError::VcpuCreationFailed(
                    format!("{}: {} (code={})", operation, hvf_code, code)
                )
            } else {
                crab_types::HypervisorError::VmCreationFailed(
                    format!("{}: {} (code={})", operation, hvf_code, code)
                )
            }
        },
    }
}