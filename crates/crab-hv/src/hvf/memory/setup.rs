//! Memory layout and setup utilities for Apple Hypervisor Framework
//!
//! Provides reusable functions for setting up guest memory with proper
//! alignment and addressing required for ARM64 execution.

use crate::hvf::ffi;
use crab_types::HypervisorError;
use std::ffi::c_void;
use libc::{size_t, c_int};

/// Standard memory layout constants for ARM64 VMs
pub mod layout {
    /// Guest code base address (aligned to page boundary)
    pub const GUEST_CODE_BASE: u64 = 0x0;
    
    /// Main memory base address (standard ARM64 layout)
    pub const MAIN_MEMORY_BASE: u64 = 0x80000000;
    
    /// Exception vector base address
    pub const VECTOR_BASE: u64 = 0xF0000000;
    
    /// Required alignment for Apple Silicon (16KB)
    pub const MEMORY_ALIGNMENT: usize = 0x4000;
    
    /// Default guest memory size (64KB for simple tests)
    pub const DEFAULT_GUEST_SIZE: usize = 64 * 1024;
}

/// Memory region with host/guest mapping information
#[derive(Debug)]
pub struct MemoryRegion {
    pub host_ptr: *mut c_void,
    pub guest_addr: u64,
    pub size: usize,
    pub flags: u64,
}

// Safety: MemoryRegion can be safely sent between threads because:
// - host_ptr points to memory that remains valid for the lifetime of the region
// - All other fields are primitive types that are Send + Sync
unsafe impl Send for MemoryRegion {}
unsafe impl Sync for MemoryRegion {}

impl MemoryRegion {
    /// Create a new memory region
    pub fn new(host_ptr: *mut c_void, guest_addr: u64, size: usize, flags: u64) -> Self {
        Self { host_ptr, guest_addr, size, flags }
    }
    
    /// Map this region into the VM
    pub fn map_to_vm(&self) -> Result<(), HypervisorError> {
        let result = unsafe {
            ffi::hv_vm_map(self.host_ptr, self.guest_addr, self.size, self.flags)
        };
        
        if result != ffi::HV_SUCCESS {
            return Err(HypervisorError::VmCreationFailed(
                format!("Memory mapping failed: {} ({})", result, ffi::decode_hvf_error(result))
            ));
        }
        
        Ok(())
    }
}

/// Allocate aligned memory for guest use
pub fn allocate_guest_memory(size: usize) -> Result<*mut c_void, HypervisorError> {
    let mut ptr: *mut c_void = std::ptr::null_mut();
    
    let result = unsafe {
        libc::posix_memalign(&mut ptr, layout::MEMORY_ALIGNMENT, size)
    };
    
    if result != 0 || ptr.is_null() {
        return Err(HypervisorError::VmCreationFailed(
            format!("Failed to allocate {}KB of aligned memory", size / 1024)
        ));
    }
    
    // Zero the memory
    unsafe {
        libc::memset(ptr, 0, size);
    }
    
    Ok(ptr)
}

/// Create a simple memory layout for testing
pub fn create_simple_layout() -> Result<MemoryRegion, HypervisorError> {
    let host_ptr = allocate_guest_memory(layout::DEFAULT_GUEST_SIZE)?;
    
    let region = MemoryRegion::new(
        host_ptr,
        layout::GUEST_CODE_BASE,
        layout::DEFAULT_GUEST_SIZE,
        ffi::HV_MEMORY_READ | ffi::HV_MEMORY_WRITE | ffi::HV_MEMORY_EXEC,
    );
    
    region.map_to_vm()?;
    
    Ok(region)
}

/// Write guest code to a memory region
pub fn write_guest_code(region: &MemoryRegion, code: &[u8], offset: usize) -> Result<(), HypervisorError> {
    if offset + code.len() > region.size {
        return Err(HypervisorError::VmCreationFailed(
            "Guest code too large for memory region".to_string()
        ));
    }
    
    unsafe {
        let dest = (region.host_ptr as *mut u8).add(offset);
        std::ptr::copy_nonoverlapping(code.as_ptr(), dest, code.len());
    }
    
    Ok(())
}

/// Write a simple halt instruction to memory
pub fn write_halt_instruction(region: &MemoryRegion, offset: usize) -> Result<(), HypervisorError> {
    let halt_instruction: [u8; 4] = [0x00, 0x00, 0x40, 0xd4]; // hlt #0 in little-endian
    write_guest_code(region, &halt_instruction, offset)
}

/// Free allocated guest memory
pub fn free_guest_memory(ptr: *mut c_void) {
    if !ptr.is_null() {
        unsafe {
            libc::free(ptr);
        }
    }
}

/// Complete memory setup for simple VM testing
pub fn setup_simple_vm_memory() -> Result<MemoryRegion, HypervisorError> {
    let region = create_simple_layout()?;
    write_halt_instruction(&region, 0)?;
    Ok(region)
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_memory_constants() {
        assert_eq!(layout::GUEST_CODE_BASE, 0x0);
        assert_eq!(layout::MAIN_MEMORY_BASE, 0x80000000);
        assert_eq!(layout::MEMORY_ALIGNMENT, 0x4000);
        assert!(layout::DEFAULT_GUEST_SIZE >= 4); // At least room for one instruction
    }
    
    #[test]
    fn test_memory_region_creation() {
        let ptr = std::ptr::null_mut();
        let region = MemoryRegion::new(ptr, 0x1000, 4096, ffi::HV_MEMORY_READ);
        assert_eq!(region.guest_addr, 0x1000);
        assert_eq!(region.size, 4096);
    }
    
    #[test]
    fn test_halt_instruction_bytes() {
        // Verify our halt instruction is correct (hlt #0 in ARM64)
        let halt: [u8; 4] = [0x00, 0x00, 0x40, 0xd4];
        let instruction_u32 = u32::from_le_bytes(halt);
        assert_eq!(instruction_u32, 0xd4400000);
    }
}