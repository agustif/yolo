//! Apple Hypervisor Framework vCPU implementation

use crab_types::{VirtualCpu, HypervisorError, VcpuId, CpuRegister, VmExit, GuestAddress};
use crate::hvf::hvf_error_to_hypervisor_error;
use crate::hvf::ffi;
use crate::hvf::arm64::setup::setup_simple_execution;
use std::sync::{Arc, Mutex};
use std::collections::HashMap;
use libc::c_void;

/// Apple Hypervisor Framework vCPU implementation
#[derive(Clone)]
pub struct HvfVcpu {
    id: VcpuId,
    vm_handle: u64,
    vcpu_handle: u64, // Raw vCPU handle from HVF
    exit_info: *mut crate::hvf::ffi::hv_vcpu_exit_t, // HVF exit info pointer (thread-safe)
    registers: Arc<Mutex<HashMap<CpuRegister, u64>>>,
}

// Safety: HvfVcpu can be safely sent between threads because all handles are thread-safe
unsafe impl Send for HvfVcpu {}
unsafe impl Sync for HvfVcpu {}

impl HvfVcpu {
    /// Create a new HVF vCPU instance
    pub fn new(id: VcpuId, vm_handle: u64) -> Result<Self, HypervisorError> {
        // Create vCPU config using the working pattern from clean_hello_vm
        let vcpu_config = unsafe { ffi::hv_vcpu_config_create() };
        if vcpu_config.is_null() {
            return Err(HypervisorError::VcpuCreationFailed(
                "Failed to create vCPU config".to_string()
            ));
        }

        // Create the vCPU using the direct FFI pattern
        let mut vcpu_raw: *mut c_void = std::ptr::null_mut();
        let mut exit_info: *mut ffi::hv_vcpu_exit_t = std::ptr::null_mut();
        
        let result = unsafe { 
            ffi::hv_vcpu_create(&mut vcpu_raw, &mut exit_info, vcpu_config) 
        };
        if result != 0 {
            return Err(hvf_error_to_hypervisor_error(result, "vCPU creation"));
        }
        
        let vcpu = Self {
            id,
            vm_handle,
            vcpu_handle: vcpu_raw as u64,
            exit_info,
            registers: Arc::new(Mutex::new(HashMap::new())),
        };

        // Initialize registers and setup using the working pattern
        vcpu.initialize_registers()?;
        
        // Use the working ARM64 setup from clean_hello_vm
        let hvf_vcpu_handle = ffi::hv_vcpu_t::from_raw(vcpu_raw as u64);
        setup_simple_execution(hvf_vcpu_handle, 0x80000000, None)
            .map_err(|_| HypervisorError::VcpuCreationFailed("Failed to setup vCPU execution".to_string()))?;

        Ok(vcpu)
    }

    /// Initialize vCPU registers with default values
    fn initialize_registers(&self) -> Result<(), HypervisorError> {
        let mut registers = self.registers.lock().unwrap();
        
        // Set default register values based on architecture
        #[cfg(target_arch = "x86_64")]
        {
            registers.insert(CpuRegister::InstructionPointer, 0);
            registers.insert(CpuRegister::StackPointer, 0);
            for i in 0..16 {
                registers.insert(CpuRegister::GeneralPurpose(i), 0);
            }
        }

        #[cfg(target_arch = "aarch64")]
        {
            registers.insert(CpuRegister::InstructionPointer, 0); // PC
            registers.insert(CpuRegister::StackPointer, 0); // SP
            for i in 0..31 {
                registers.insert(CpuRegister::GeneralPurpose(i), 0); // X0-X30
            }
        }

        Ok(())
    }

    /// Get the vCPU handle for HVF calls
    pub fn handle(&self) -> u64 {
        self.vcpu_handle
    }

    /// Get the VM handle
    pub fn vm_handle(&self) -> u64 {
        self.vm_handle
    }

    /// Parse HVF exit information into VmExit using Apple's exit structure
    fn parse_exit_info(&self) -> VmExit {
        if self.exit_info.is_null() {
            return VmExit::Halt;
        }
        
        // Safely read the exit info structure that Apple provides
        let exit_info = unsafe { *self.exit_info };
        
        match exit_info.reason {
            ffi::HV_EXIT_REASON_CANCELED => VmExit::Shutdown,
            ffi::HV_EXIT_REASON_VTIMER_ACTIVATED => VmExit::Interrupt { vector: 27 },
            ffi::HV_EXIT_REASON_EXCEPTION => {
                self.handle_exception_exit(&exit_info.exception)
            }
            _ => VmExit::Unknown { code: exit_info.reason },
        }
    }
    
    /// Handle exception-type exits using Apple's exit exception structure
    fn handle_exception_exit(&self, exception: &ffi::hv_vcpu_exit_exception_t) -> VmExit {
        let syndrome = exception.syndrome;
        let exception_class = (syndrome >> 26) & 0x3f;
        
        // ARM64 Exception Class constants
        const EC_DATA_ABORT_LOWER_EL: u64 = 0x24;
        const EC_DATA_ABORT_SAME_EL: u64 = 0x25;
        
        match exception_class {
            EC_DATA_ABORT_LOWER_EL | EC_DATA_ABORT_SAME_EL => {
                let is_write = (syndrome & (1 << 6)) != 0; // WnR bit
                let access_size = 1 << ((syndrome >> 22) & 0x3); // SAS field
                let fault_address = exception.physical_address;
                
                // Check if this is a write to our console device
                if is_write && fault_address == 0x10000000 {
                    // Read the data from the appropriate register (X1 for our simple case)
                    if let Ok(data) = self.get_register(CpuRegister::GeneralPurpose(1)) {
                        return VmExit::MemoryAccess {
                            gpa: GuestAddress(fault_address),
                            is_write,
                            data_size: access_size as u8,
                            data: Some(data),
                        };
                    }
                }
                
                // Other memory access
                VmExit::MemoryAccess {
                    gpa: GuestAddress(fault_address),
                    is_write,
                    data_size: access_size as u8,
                    data: None,
                }
            }
            _ => {
                // Other exceptions (halt instruction, etc.)
                VmExit::Halt
            }
        }
    }
    

}

impl VirtualCpu for HvfVcpu {
    fn set_register(&self, reg: CpuRegister, value: u64) -> Result<(), HypervisorError> {
        if let Some(hvf_reg) = Self::cpu_reg_to_hvf_reg(reg) {
            // Call actual HVF register write using raw handle
            #[cfg(target_arch = "x86_64")]
            {
                unsafe {
                    let result = ffi::hv_vcpu_write_register(self.vcpu_handle as *mut c_void, hvf_reg, value);
                    if result != 0 {
                        return Err(hvf_error_to_hypervisor_error(result, "Register write"));
                    }
                }
            }
            #[cfg(target_arch = "aarch64")]
            {
                unsafe {
                    let result = ffi::hv_vcpu_set_reg(self.vcpu_handle as *mut c_void, hvf_reg, value);
                    if result != 0 {
                        return Err(hvf_error_to_hypervisor_error(result, "Register write"));
                    }
                }
            }
        }
        
        // Always update local cache
        let mut registers = self.registers.lock().unwrap();
        registers.insert(reg, value);
        
        Ok(())
    }

    fn get_register(&self, reg: CpuRegister) -> Result<u64, HypervisorError> {
        if let Some(hvf_reg) = Self::cpu_reg_to_hvf_reg(reg) {
            // Call actual HVF register read using raw handle
            let mut value: u64 = 0;
            #[cfg(target_arch = "x86_64")]
            {
                unsafe {
                    let result = ffi::hv_vcpu_read_register(self.vcpu_handle as *mut c_void, hvf_reg, &mut value);
                    if result != 0 {
                        return Err(hvf_error_to_hypervisor_error(result, "Register read"));
                    }
                }
            }
            #[cfg(target_arch = "aarch64")]
            {
                unsafe {
                    let result = ffi::hv_vcpu_get_reg(self.vcpu_handle as *mut c_void, hvf_reg, &mut value);
                    if result != 0 {
                        return Err(hvf_error_to_hypervisor_error(result, "Register read"));
                    }
                }
            }
            
            // Update local cache
            let mut registers = self.registers.lock().unwrap();
            registers.insert(reg, value);
            
            return Ok(value);
        }
        
        // Fallback to local cache
        let registers = self.registers.lock().unwrap();
        Ok(registers.get(&reg).copied().unwrap_or(0))
    }

    fn run(&self) -> Result<VmExit, HypervisorError> {
        // Use the working pattern from clean_hello_vm - direct FFI call
        unsafe {
            let result = ffi::hv_vcpu_run(self.vcpu_handle as *mut c_void);
            if result != 0 {
                return Err(hvf_error_to_hypervisor_error(result, "vCPU run"));
            }
        }
        
        // Parse exit reason from HVF using the exit info structure
        Ok(self.parse_exit_info())
    }

    fn id(&self) -> VcpuId {
        self.id
    }

    fn inject_interrupt(&self, vector: u32) -> Result<(), HypervisorError> {
        if vector > 255 {
            return Err(HypervisorError::VcpuCreationFailed(
                format!("Invalid interrupt vector: {}", vector)
            ));
        }

        // For Apple Silicon, use appropriate interrupt injection API
        #[cfg(target_arch = "aarch64")]
        {
            // TODO: Use proper ARM64 interrupt injection API
            // For now, just validate the call
        }
        #[cfg(target_arch = "x86_64")]
        {
            unsafe {
                let mut vcpu_raw = self.vcpu_handle as *mut c_void;
                let result = ffi::hv_vcpu_interrupt(&mut vcpu_raw);
                if result != 0 {
                    return Err(hvf_error_to_hypervisor_error(result, "Interrupt injection"));
                }
            }
        }
        
        Ok(())
    }
}

impl Drop for HvfVcpu {
    fn drop(&mut self) {
        // Ensure cleanup happens using raw handle
        if self.vcpu_handle != 0 {
            unsafe {
                let _ = ffi::hv_vcpu_destroy(self.vcpu_handle as *mut c_void); // Ignore errors in drop
            }
        }
    }
}

// Helper functions for register conversion
impl HvfVcpu {
    /// Convert CpuRegister to HVF register ID (architecture-specific)
    #[cfg(target_arch = "x86_64")]
    fn cpu_reg_to_hvf_reg(reg: CpuRegister) -> Option<u32> {
        match reg {
            CpuRegister::InstructionPointer => Some(0), // HV_X86_RIP
            CpuRegister::StackPointer => Some(8),       // HV_X86_RSP
            CpuRegister::GeneralPurpose(0) => Some(2),  // HV_X86_RAX
            CpuRegister::GeneralPurpose(1) => Some(3),  // HV_X86_RBX
            CpuRegister::GeneralPurpose(2) => Some(4),  // HV_X86_RCX
            CpuRegister::GeneralPurpose(3) => Some(5),  // HV_X86_RDX
            _ => None, // TODO: Add more register mappings
        }
    }

    /// Convert CpuRegister to HVF register ID (ARM64)
    #[cfg(target_arch = "aarch64")]
    fn cpu_reg_to_hvf_reg(reg: CpuRegister) -> Option<u32> {
        match reg {
            CpuRegister::InstructionPointer => Some(32), // HV_REG_PC
            CpuRegister::StackPointer => Some(31),       // HV_REG_SP
            CpuRegister::GeneralPurpose(n) if n <= 30 => Some(n as u32), // X0-X30
            _ => None,
        }
    }
}