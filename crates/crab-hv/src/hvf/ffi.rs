//! Direct FFI bindings to Apple Hypervisor.framework
//!
//! Provides low-level access to hypervisor functionality for performance-critical
//! operations. Use with caution as these are unsafe operations.

#![allow(non_camel_case_types)]

use libc::{c_int, c_void, size_t};

// Link against macOS Hypervisor framework
#[cfg(target_os = "macos")]
#[link(name = "Hypervisor", kind = "framework")]
extern "C" {}

/// Raw FFI types (not exposed publicly)
type hv_vm_config_raw_t = *mut c_void;
type hv_vm_raw_t = *mut c_void;
type hv_vcpu_raw_t = *mut c_void;
type hv_vcpu_config_raw_t = *mut c_void;

/// Thread-safe opaque handle to a virtual machine config (Apple Silicon)
#[derive(Debug, Clone, Copy)]
pub struct hv_vm_config_t(hv_vm_config_raw_t);

/// Thread-safe opaque handle to a virtual machine
#[derive(Debug, Clone, Copy)]
pub struct hv_vm_t(hv_vm_raw_t);

/// Thread-safe opaque handle to a virtual CPU
#[derive(Debug, Clone, Copy)]
pub struct hv_vcpu_t(hv_vcpu_raw_t);

/// Thread-safe opaque handle to a virtual CPU config (Apple Silicon)
#[derive(Debug, Clone, Copy)]
pub struct hv_vcpu_config_t(hv_vcpu_config_raw_t);

/// vCPU exit exception information (matches Apple's hv_vcpu_exit_exception_t)
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct hv_vcpu_exit_exception_t {
    pub syndrome: hv_exception_syndrome_t,      // ESR_ELx value
    pub virtual_address: hv_exception_address_t, // FAR_ELx value  
    pub physical_address: hv_ipa_t,             // Physical fault address
}

/// vCPU exit information (matches Apple's hv_vcpu_exit_t)
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct hv_vcpu_exit_t {
    pub reason: hv_exit_reason_t,
    pub exception: hv_vcpu_exit_exception_t,
}

// Safety: HVF handles are thread-safe according to Apple's documentation
unsafe impl Send for hv_vm_config_t {}
unsafe impl Sync for hv_vm_config_t {}
unsafe impl Send for hv_vm_t {}
unsafe impl Sync for hv_vm_t {}
unsafe impl Send for hv_vcpu_t {}
unsafe impl Sync for hv_vcpu_t {}
unsafe impl Send for hv_vcpu_config_t {}
unsafe impl Sync for hv_vcpu_config_t {}

// Safety: Exit structures are plain data and thread-safe
unsafe impl Send for hv_vcpu_exit_t {}
unsafe impl Sync for hv_vcpu_exit_t {}
unsafe impl Send for hv_vcpu_exit_exception_t {}
unsafe impl Sync for hv_vcpu_exit_exception_t {}

impl hv_vcpu_t {
    pub fn as_raw(self) -> hv_vcpu_raw_t {
        self.0
    }
    
    pub fn is_null(self) -> bool {
        self.0.is_null()
    }
    
    pub fn from_raw(raw: u64) -> Self {
        hv_vcpu_t(raw as hv_vcpu_raw_t)
    }
}

impl hv_vcpu_exit_t {
    /// Create a zeroed exit info structure
    pub fn zeroed() -> Self {
        Self {
            reason: HV_EXIT_REASON_UNKNOWN,
            exception: hv_vcpu_exit_exception_t {
                syndrome: 0,
                virtual_address: 0,
                physical_address: 0,
            }
        }
    }
    
    /// Check if this is a valid exit (reason is not unknown)
    pub fn is_valid(self) -> bool {
        self.reason != HV_EXIT_REASON_UNKNOWN
    }
}

impl hv_vm_config_t {
    pub fn as_raw(self) -> hv_vm_config_raw_t {
        self.0
    }
    
    pub fn is_null(self) -> bool {
        self.0.is_null()
    }
}

impl hv_vcpu_config_t {
    pub fn as_raw(self) -> hv_vcpu_config_raw_t {
        self.0
    }
    
    pub fn is_null(self) -> bool {
        self.0.is_null()
    }
}

/// Guest physical address type
pub type hv_gpaddr_t = u64;

/// Guest virtual address type  
pub type hv_gvaddr_t = u64;

/// Exit reason type
pub type hv_exit_reason_t = u32;

/// System register type for ARM64
pub type hv_sys_reg_t = u32;

/// Exception syndrome type (corresponds to ESR_ELx)
pub type hv_exception_syndrome_t = u64;

/// Exception virtual address type (corresponds to FAR_ELx)
pub type hv_exception_address_t = u64;

/// Intermediate physical address type
pub type hv_ipa_t = u64;

/// Memory protection flags
pub type hv_memory_flags_t = u64;

// Exit reason constants (from actual Apple headers)
pub const HV_EXIT_REASON_CANCELED: hv_exit_reason_t = 0;
pub const HV_EXIT_REASON_EXCEPTION: hv_exit_reason_t = 1;
pub const HV_EXIT_REASON_VTIMER_ACTIVATED: hv_exit_reason_t = 2;
pub const HV_EXIT_REASON_UNKNOWN: hv_exit_reason_t = 3;

// Apple HVF error codes (from hv_error.h)
pub const HV_SUCCESS: c_int = 0;
pub const HV_ERROR: c_int = -85377023;        // 0xfae94001
pub const HV_BUSY: c_int = -85377022;         // 0xfae94002  
pub const HV_BAD_ARGUMENT: c_int = -85377021; // 0xfae94003
pub const HV_NO_RESOURCES: c_int = -85377019; // 0xfae94005
pub const HV_NO_DEVICE: c_int = -85377018;    // 0xfae94006
pub const HV_DENIED: c_int = -85377017;       // 0xfae94007
pub const HV_FAULT: c_int = -85377016;        // 0xfae94008
pub const HV_UNSUPPORTED: c_int = -85377009;  // 0xfae9400f

// ARM64 System Register constants (from Apple headers)
#[cfg(target_arch = "aarch64")]
pub const HV_SYS_REG_SP_EL0: u32 = 0xc208;
#[cfg(target_arch = "aarch64")]
pub const HV_SYS_REG_SP_EL1: u32 = 0xe208;
#[cfg(target_arch = "aarch64")]
pub const HV_SYS_REG_VBAR_EL1: u32 = 0xc600;

/// Decode Apple HVF error codes into human-readable strings
pub fn decode_hvf_error(code: c_int) -> &'static str {
    match code {
        HV_SUCCESS => "HV_SUCCESS: Operation completed successfully",
        HV_ERROR => "HV_ERROR: General error",
        HV_BUSY => "HV_BUSY: Resource is busy",
        HV_BAD_ARGUMENT => "HV_BAD_ARGUMENT: Invalid argument provided",
        HV_NO_RESOURCES => "HV_NO_RESOURCES: Insufficient resources",
        HV_NO_DEVICE => "HV_NO_DEVICE: Device not found",
        HV_DENIED => "HV_DENIED: Operation denied (permissions/entitlements)",
        HV_FAULT => "HV_FAULT: Memory or hardware fault",
        HV_UNSUPPORTED => "HV_UNSUPPORTED: Unsupported operation",
        _ => "UNKNOWN_HV_ERROR: Unrecognized error code",
    }
}

/// VM configuration options
pub type hv_vm_options_t = u64;

/// vCPU configuration options
pub type hv_vcpu_options_t = u64;

// Memory protection flags
pub const HV_MEMORY_READ: hv_memory_flags_t = 1 << 0;
pub const HV_MEMORY_WRITE: hv_memory_flags_t = 1 << 1;
pub const HV_MEMORY_EXEC: hv_memory_flags_t = 1 << 2;

// VM options
pub const HV_VM_DEFAULT: hv_vm_options_t = 0;

// vCPU options  
pub const HV_VCPU_DEFAULT: hv_vcpu_options_t = 0;

// Register identifiers (x86_64)
#[cfg(target_arch = "x86_64")]
pub type hv_x86_reg_t = u32;

#[cfg(target_arch = "x86_64")]
pub const HV_X86_RAX: hv_x86_reg_t = 0;
#[cfg(target_arch = "x86_64")]
pub const HV_X86_RBX: hv_x86_reg_t = 1;
#[cfg(target_arch = "x86_64")]
pub const HV_X86_RCX: hv_x86_reg_t = 2;
#[cfg(target_arch = "x86_64")]
pub const HV_X86_RDX: hv_x86_reg_t = 3;
#[cfg(target_arch = "x86_64")]
pub const HV_X86_RSI: hv_x86_reg_t = 4;
#[cfg(target_arch = "x86_64")]
pub const HV_X86_RDI: hv_x86_reg_t = 5;
#[cfg(target_arch = "x86_64")]
pub const HV_X86_RSP: hv_x86_reg_t = 6;
#[cfg(target_arch = "x86_64")]
pub const HV_X86_RBP: hv_x86_reg_t = 7;
#[cfg(target_arch = "x86_64")]
pub const HV_X86_RIP: hv_x86_reg_t = 16;
#[cfg(target_arch = "x86_64")]
pub const HV_X86_RFLAGS: hv_x86_reg_t = 17;

// Register identifiers (ARM64)
#[cfg(target_arch = "aarch64")]
pub type hv_reg_t = u32;

#[cfg(target_arch = "aarch64")]
pub const HV_REG_X0: hv_reg_t = 0;
#[cfg(target_arch = "aarch64")]
pub const HV_REG_X1: hv_reg_t = 1;
#[cfg(target_arch = "aarch64")]
pub const HV_REG_X2: hv_reg_t = 2;
#[cfg(target_arch = "aarch64")]
pub const HV_REG_X3: hv_reg_t = 3;
#[cfg(target_arch = "aarch64")]
pub const HV_REG_SP: hv_reg_t = 31;
#[cfg(target_arch = "aarch64")]
pub const HV_REG_PC: hv_reg_t = 32;
#[cfg(target_arch = "aarch64")]
pub const HV_REG_CPSR: hv_reg_t = 34;

extern "C" {
    /// Create a VM configuration (Apple Silicon)
    pub fn hv_vm_config_create() -> hv_vm_config_raw_t;
    
    /// Create a virtual machine instance
    pub fn hv_vm_create(config: hv_vm_config_raw_t) -> c_int;
    
    /// Destroy a virtual machine instance
    pub fn hv_vm_destroy() -> c_int;
    
    /// Map host memory into guest physical address space
    pub fn hv_vm_map(
        uva: *const c_void,
        gpa: hv_gpaddr_t,
        size: size_t,
        flags: hv_memory_flags_t,
    ) -> c_int;
    
    /// Unmap memory from guest physical address space
    pub fn hv_vm_unmap(gpa: hv_gpaddr_t, size: size_t) -> c_int;
    
    /// Create a vCPU configuration (Apple Silicon)
    pub fn hv_vcpu_config_create() -> hv_vcpu_config_raw_t;
    
    /// Create a virtual CPU instance (Apple Silicon)
    pub fn hv_vcpu_create(
        vcpu: *mut hv_vcpu_raw_t, 
        exit_info: *mut *mut hv_vcpu_exit_t,
        config: hv_vcpu_config_raw_t
    ) -> c_int;
    
    /// Destroy a virtual CPU instance
    pub fn hv_vcpu_destroy(vcpu: hv_vcpu_raw_t) -> c_int;
    
    /// Run the virtual CPU
    pub fn hv_vcpu_run(vcpu: hv_vcpu_raw_t) -> c_int;
    
    /// Interrupt execution of a virtual CPU
    pub fn hv_vcpu_interrupt(vcpu: *mut hv_vcpu_raw_t) -> c_int;
}

// x86_64 specific functions
#[cfg(target_arch = "x86_64")]
extern "C" {
    /// Read x86_64 register value
    pub fn hv_vcpu_read_register(vcpu: hv_vcpu_raw_t, reg: hv_x86_reg_t, value: *mut u64) -> c_int;
    
    /// Write x86_64 register value
    pub fn hv_vcpu_write_register(vcpu: hv_vcpu_raw_t, reg: hv_x86_reg_t, value: u64) -> c_int;
}

// ARM64 specific functions
#[cfg(target_arch = "aarch64")]
extern "C" {
    /// Read ARM64 register value
    pub fn hv_vcpu_get_reg(vcpu: hv_vcpu_raw_t, reg: hv_reg_t, value: *mut u64) -> c_int;
    
    /// Write ARM64 register value
    pub fn hv_vcpu_set_reg(vcpu: hv_vcpu_raw_t, reg: hv_reg_t, value: u64) -> c_int;
    
    /// Read ARM64 system register value
    pub fn hv_vcpu_get_sys_reg(vcpu: hv_vcpu_raw_t, reg: u32, value: *mut u64) -> c_int;
    
    /// Write ARM64 system register value
    pub fn hv_vcpu_set_sys_reg(vcpu: hv_vcpu_raw_t, reg: u32, value: u64) -> c_int;
    
    /// Set debug exception trapping
    pub fn hv_vcpu_set_trap_debug_exceptions(vcpu: hv_vcpu_raw_t, enable: bool) -> c_int;

}

/// Safe wrapper for VM config creation (Apple Silicon)
#[cfg(target_arch = "aarch64")]
pub fn create_vm_config() -> Result<hv_vm_config_t, crate::hvf::HvfErrorCode> {
    let config_raw = unsafe { hv_vm_config_create() };
    if config_raw.is_null() {
        Err(crate::hvf::HvfErrorCode::from(-1)) // Config creation failed
    } else {
        Ok(hv_vm_config_t(config_raw))
    }
}

/// Safe wrapper for vCPU config creation (Apple Silicon)  
#[cfg(target_arch = "aarch64")]
pub fn create_vcpu_config() -> Result<hv_vcpu_config_t, crate::hvf::HvfErrorCode> {
    let config_raw = unsafe { hv_vcpu_config_create() };
    if config_raw.is_null() {
        Err(crate::hvf::HvfErrorCode::from(-1)) // Config creation failed
    } else {
        Ok(hv_vcpu_config_t(config_raw))
    }
}

/// Safe wrapper for VM creation
pub fn create_vm() -> Result<(), crate::hvf::HvfErrorCode> {
    #[cfg(target_arch = "aarch64")]
    {
        // Apple Silicon: Create config first, then VM
        let config = create_vm_config()?;
        let result = unsafe { hv_vm_create(config.0) };
        if result == 0 {
            Ok(())
        } else {
            Err(crate::hvf::HvfErrorCode::from(result))
        }
    }
    #[cfg(target_arch = "x86_64")]
    {
        // Intel: Can use NULL for default config
        let result = unsafe { hv_vm_create(std::ptr::null_mut()) };
        if result == 0 {
            Ok(())
        } else {
            Err(crate::hvf::HvfErrorCode::from(result))
        }
    }
}

/// Safe wrapper for VM destruction
pub fn destroy_vm() -> Result<(), crate::hvf::HvfErrorCode> {
    let result = unsafe { hv_vm_destroy() };
    if result == 0 {
        Ok(())
    } else {
        Err(crate::hvf::HvfErrorCode::from(result))
    }
}

/// Safe wrapper for vCPU creation
pub fn create_vcpu() -> Result<(hv_vcpu_t, *mut hv_vcpu_exit_t), crate::hvf::HvfErrorCode> {
    #[cfg(target_arch = "aarch64")]
    {
        // Apple Silicon: Create config first, then vCPU
        let config = create_vcpu_config()?;
        let mut vcpu_raw: hv_vcpu_raw_t = std::ptr::null_mut();
        let mut exit_info_ptr: *mut hv_vcpu_exit_t = std::ptr::null_mut();
        
        let result = unsafe { hv_vcpu_create(&mut vcpu_raw, &mut exit_info_ptr, config.0) };
        if result == 0 {
            Ok((hv_vcpu_t(vcpu_raw), exit_info_ptr))
        } else {
            Err(crate::hvf::HvfErrorCode::from(result))
        }
    }
    #[cfg(target_arch = "x86_64")]
    {
        // Intel: Can use NULL for default config
        let mut vcpu_raw: hv_vcpu_raw_t = std::ptr::null_mut();
        let mut exit_info_ptr: *mut hv_vcpu_exit_t = std::ptr::null_mut();
        
        let result = unsafe { hv_vcpu_create(&mut vcpu_raw, &mut exit_info_ptr, std::ptr::null_mut()) };
        if result == 0 {
            Ok((hv_vcpu_t(vcpu_raw), exit_info_ptr))
        } else {
            Err(crate::hvf::HvfErrorCode::from(result))
        }
    }
}

/// Safe wrapper for vCPU destruction
pub fn destroy_vcpu(vcpu: hv_vcpu_t) -> Result<(), crate::hvf::HvfErrorCode> {
    let result = unsafe { hv_vcpu_destroy(vcpu.as_raw()) };
    if result == 0 {
        Ok(())
    } else {
        Err(crate::hvf::HvfErrorCode::from(result))
    }
}

/// Safe wrapper for memory mapping
pub fn map_memory(
    host_ptr: *const c_void,
    gpa: u64,
    size: usize,
    flags: hv_memory_flags_t,
) -> Result<(), crate::hvf::HvfErrorCode> {
    let result = unsafe { hv_vm_map(host_ptr, gpa, size, flags) };
    if result == 0 {
        Ok(())
    } else {
        Err(crate::hvf::HvfErrorCode::from(result))
    }
}

/// Safe wrapper for memory unmapping
pub fn unmap_memory(gpa: u64, size: usize) -> Result<(), crate::hvf::HvfErrorCode> {
    let result = unsafe { hv_vm_unmap(gpa, size) };
    if result == 0 {
        Ok(())
    } else {
        Err(crate::hvf::HvfErrorCode::from(result))
    }
}