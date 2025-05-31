//! ARM64-specific vCPU setup utilities for Apple Hypervisor Framework
//!
//! Provides reusable functions for configuring ARM64 vCPUs with proper
//! system register values required for successful execution.

use crate::hvf::ffi;
use crab_types::HypervisorError;

/// ARM64 Exception Levels and CPU modes
pub mod cpu_modes {
    /// EL1 Handler mode (EL1 with its own stack) - Required for proper execution
    pub const EL1H_MODE: u64 = 0x3c5;
    
    /// EL1 Thread mode (EL1 using EL0 stack) - Less common
    pub const EL1T_MODE: u64 = 0x3c4;
    
    /// EL0 User mode
    pub const EL0_MODE: u64 = 0x000;
}

/// Default memory layout constants for ARM64 VMs
pub mod memory_layout {
    /// Main memory base address (standard ARM64 VM layout)
    pub const MAIN_MEMORY_BASE: u64 = 0x80000000;
    
    /// Reset vector/exception table base address
    pub const VECTOR_BASE: u64 = 0xF0000000;
    
    /// Default stack pointer for EL0
    pub const DEFAULT_SP_EL0: u64 = MAIN_MEMORY_BASE + 0x4000;
    
    /// Default stack pointer for EL1  
    pub const DEFAULT_SP_EL1: u64 = MAIN_MEMORY_BASE + 0x8000;
}

/// Configure ARM64 vCPU for basic execution (PC set separately)
pub fn setup_basic_cpu_state(
    vcpu: ffi::hv_vcpu_t,
    entry_point: u64,
) -> Result<(), HypervisorError> {
    // Configure default stack pointers
    setup_default_stack_pointers(vcpu)?;
    
    // Enable debug exception trapping
    enable_debug_trapping(vcpu)?;
    
    // Set CPU mode to EL1 Handler mode (required for proper execution)
    set_cpu_mode(vcpu, cpu_modes::EL1H_MODE)?;
    
    // Set program counter LAST
    set_program_counter(vcpu, entry_point)?;
    
    Ok(())
}

/// Set CPU mode via CPSR register
pub fn set_cpu_mode(vcpu: ffi::hv_vcpu_t, mode: u64) -> Result<(), HypervisorError> {
    unsafe {
        let result = ffi::hv_vcpu_set_reg(vcpu.as_raw(), ffi::HV_REG_CPSR, mode);
        if result != 0 {
            return Err(HypervisorError::VcpuCreationFailed(
                format!("Failed to set CPSR: {} ({})", result, ffi::decode_hvf_error(result))
            ));
        }
    }
    Ok(())
}

/// Set program counter (PC) register
pub fn set_program_counter(vcpu: ffi::hv_vcpu_t, address: u64) -> Result<(), HypervisorError> {
    unsafe {
        let result = ffi::hv_vcpu_set_reg(vcpu.as_raw(), ffi::HV_REG_PC, address);
        if result != 0 {
            return Err(HypervisorError::VcpuCreationFailed(
                format!("Failed to set PC: {} ({})", result, ffi::decode_hvf_error(result))
            ));
        }
    }
    Ok(())
}

/// Set exception vector base address (VBAR_EL1)
pub fn set_exception_vector_base(vcpu: ffi::hv_vcpu_t, base_address: u64) -> Result<(), HypervisorError> {
    unsafe {
        let result = ffi::hv_vcpu_set_sys_reg(vcpu.as_raw(), ffi::HV_SYS_REG_VBAR_EL1, base_address);
        if result != 0 {
            return Err(HypervisorError::VcpuCreationFailed(
                format!("Failed to set VBAR_EL1: {} ({})", result, ffi::decode_hvf_error(result))
            ));
        }
    }
    Ok(())
}

/// Configure stack pointers for both EL0 and EL1
pub fn setup_stack_pointers(
    vcpu: ffi::hv_vcpu_t, 
    sp_el0: u64, 
    sp_el1: u64
) -> Result<(), HypervisorError> {
    // Set EL0 stack pointer
    unsafe {
        let result = ffi::hv_vcpu_set_sys_reg(vcpu.as_raw(), ffi::HV_SYS_REG_SP_EL0, sp_el0);
        if result != 0 {
            return Err(HypervisorError::VcpuCreationFailed(
                format!("Failed to set SP_EL0: {} ({})", result, ffi::decode_hvf_error(result))
            ));
        }
    }
    
    // Set EL1 stack pointer
    unsafe {
        let result = ffi::hv_vcpu_set_sys_reg(vcpu.as_raw(), ffi::HV_SYS_REG_SP_EL1, sp_el1);
        if result != 0 {
            return Err(HypervisorError::VcpuCreationFailed(
                format!("Failed to set SP_EL1: {} ({})", result, ffi::decode_hvf_error(result))
            ));
        }
    }
    
    Ok(())
}

/// Setup default stack pointers using standard memory layout
pub fn setup_default_stack_pointers(vcpu: ffi::hv_vcpu_t) -> Result<(), HypervisorError> {
    setup_stack_pointers(
        vcpu,
        memory_layout::DEFAULT_SP_EL0,
        memory_layout::DEFAULT_SP_EL1,
    )
}

/// Enable debug exception trapping (required for BRK instruction handling)
pub fn enable_debug_trapping(vcpu: ffi::hv_vcpu_t) -> Result<(), HypervisorError> {
    unsafe {
        let result = ffi::hv_vcpu_set_trap_debug_exceptions(vcpu.as_raw(), true);
        if result != 0 {
            return Err(HypervisorError::VcpuCreationFailed(
                format!("Failed to enable debug trapping: {} ({})", result, ffi::decode_hvf_error(result))
            ));
        }
    }
    Ok(())
}

/// Complete ARM64 vCPU setup for simple execution scenarios
pub fn setup_simple_execution(
    vcpu: ffi::hv_vcpu_t,
    entry_point: u64,
    vector_base: Option<u64>,
) -> Result<(), HypervisorError> {
    // Set exception vector base FIRST if provided (before any other setup)
    if let Some(vbar) = vector_base {
        set_exception_vector_base(vcpu, vbar)?;
    }
    
    // Configure stack pointers
    setup_default_stack_pointers(vcpu)?;
    
    // Enable debug exception trapping
    enable_debug_trapping(vcpu)?;
    
    // Set CPU mode to EL1 Handler mode
    set_cpu_mode(vcpu, cpu_modes::EL1H_MODE)?;
    
    // Set program counter ABSOLUTELY LAST
    set_program_counter(vcpu, entry_point)?;
    
    Ok(())
}

/// Read current CPU mode from CPSR
pub fn get_cpu_mode(vcpu: ffi::hv_vcpu_t) -> Result<u64, HypervisorError> {
    let mut cpsr: u64 = 0;
    unsafe {
        let result = ffi::hv_vcpu_get_reg(vcpu.as_raw(), ffi::HV_REG_CPSR, &mut cpsr);
        if result != 0 {
            return Err(HypervisorError::VcpuCreationFailed(
                format!("Failed to read CPSR: {} ({})", result, ffi::decode_hvf_error(result))
            ));
        }
    }
    Ok(cpsr)
}

/// Read current program counter
pub fn get_program_counter(vcpu: ffi::hv_vcpu_t) -> Result<u64, HypervisorError> {
    let mut pc: u64 = 0;
    unsafe {
        let result = ffi::hv_vcpu_get_reg(vcpu.as_raw(), ffi::HV_REG_PC, &mut pc);
        if result != 0 {
            return Err(HypervisorError::VcpuCreationFailed(
                format!("Failed to read PC: {} ({})", result, ffi::decode_hvf_error(result))
            ));
        }
    }
    Ok(pc)
}

/// Validate vCPU setup by checking key registers
pub fn validate_vcpu_setup(vcpu: ffi::hv_vcpu_t) -> Result<(), HypervisorError> {
    // Check that CPSR is set to a valid mode
    let cpsr = get_cpu_mode(vcpu)?;
    if cpsr == 0 {
        return Err(HypervisorError::VcpuCreationFailed(
            "CPSR is zero - CPU mode not properly configured".to_string()
        ));
    }
    
    // Check that PC register access works (PC=0 is valid for our memory layout)
    let _pc = get_program_counter(vcpu)?;
    // Note: PC=0 is valid since we map guest memory starting at 0x0
    
    // Additional validation: check if CPSR indicates correct mode
    if cpsr != cpu_modes::EL1H_MODE {
        return Err(HypervisorError::VcpuCreationFailed(
            format!("CPU mode mismatch: expected 0x{:x}, got 0x{:x}", cpu_modes::EL1H_MODE, cpsr)
        ));
    }
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_cpu_mode_constants() {
        assert_eq!(cpu_modes::EL1H_MODE, 0x3c5);
        assert_eq!(cpu_modes::EL1T_MODE, 0x3c4);
        assert_eq!(cpu_modes::EL0_MODE, 0x000);
    }
    
    #[test]
    fn test_memory_layout_constants() {
        assert_eq!(memory_layout::MAIN_MEMORY_BASE, 0x80000000);
        assert_eq!(memory_layout::VECTOR_BASE, 0xF0000000);
        assert!(memory_layout::DEFAULT_SP_EL0 > memory_layout::MAIN_MEMORY_BASE);
        assert!(memory_layout::DEFAULT_SP_EL1 > memory_layout::DEFAULT_SP_EL0);
    }
}