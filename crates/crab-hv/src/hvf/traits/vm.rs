//! Apple Hypervisor Framework VM implementation

use crab_types::{VirtualMachine, HypervisorError, GuestAddress, VcpuId, GuestMemory, MemoryError};
use crate::hvf::hvf_error_to_hypervisor_error;
use crate::hvf::traits::vcpu::HvfVcpu;
use crate::hvf::ffi;
use crate::hvf::memory::setup::{allocate_guest_memory, free_guest_memory, MemoryRegion};
use crate::hvf::memory::guest_memory::HvfGuestMemory;
use std::sync::{Arc, Mutex};
use std::collections::HashMap;

/// Apple Hypervisor Framework VM implementation
pub struct HvfVm {
    vm_handle: Option<u64>, // HVF VM handle (will be populated by actual HVF calls)
    memory_size: Arc<Mutex<u64>>,
    memory_mapped: Arc<Mutex<bool>>, // Track if memory has been mapped
    host_memory: Arc<Mutex<Option<usize>>>, // Host memory pointer as usize for thread safety
    memory_region: Arc<Mutex<Option<MemoryRegion>>>, // Memory region for management
    guest_memory: HvfGuestMemory, // Guest memory interface
    vcpus: Arc<Mutex<HashMap<u32, HvfVcpu>>>,
    next_vcpu_id: Arc<Mutex<u32>>,
}

impl HvfVm {
    /// Create a new HVF VM instance
    pub fn new() -> Result<Self, HypervisorError> {
        // Create VM config first
        let vm_config = unsafe { ffi::hv_vm_config_create() };
        if vm_config.is_null() {
            return Err(HypervisorError::VmCreationFailed(
                "Failed to create VM config".to_string()
            ));
        }

        // Create the VM using the working pattern from clean_hello_vm
        let result = unsafe { ffi::hv_vm_create(vm_config) };
        if result != 0 {
            return Err(hvf_error_to_hypervisor_error(result, "VM creation"));
        }
        
        let memory_size = Arc::new(Mutex::new(0));
        let host_memory = Arc::new(Mutex::new(None));
        let guest_memory = HvfGuestMemory::new(
            host_memory.clone(), 
            memory_size.clone(), 
            GuestAddress(0x80000000) // Base address for guest memory
        );
        
        Ok(Self {
            vm_handle: Some(1), // HVF doesn't return a handle, it's a global VM
            memory_size,
            memory_mapped: Arc::new(Mutex::new(false)),
            host_memory,
            memory_region: Arc::new(Mutex::new(None)),
            guest_memory,
            vcpus: Arc::new(Mutex::new(HashMap::new())),
            next_vcpu_id: Arc::new(Mutex::new(0)),
        })
    }

    /// Get the VM handle for HVF calls
    pub fn handle(&self) -> Option<u64> {
        self.vm_handle
    }



    /// Get host memory pointer for direct access (unsafe)
    pub fn get_host_memory_ptr(&self) -> Option<*mut std::ffi::c_void> {
        let host_memory = self.host_memory.lock().unwrap();
        host_memory.map(|addr| addr as *mut std::ffi::c_void)
    }
}

impl VirtualMachine for HvfVm {
    type Vcpu = HvfVcpu;

    fn set_memory_size(&self, size_bytes: u64) -> Result<(), HypervisorError> {
        // Validate memory size
        if size_bytes == 0 {
            return Err(HypervisorError::VmCreationFailed(
                "Memory size cannot be zero".to_string()
            ));
        }

        // Check alignment (Apple Silicon requires 16KB alignment)
        if size_bytes % 16384 != 0 {
            return Err(HypervisorError::MemoryMappingFailed(
                "Memory size must be 16KB aligned".to_string()
            ));
        }

        let mut memory_size = self.memory_size.lock().unwrap();
        *memory_size = size_bytes;

        // Use the working pattern from clean_hello_vm.rs
        let memory = allocate_guest_memory(size_bytes as usize)
            .map_err(|_| HypervisorError::MemoryMappingFailed("Failed to allocate guest memory".to_string()))?;
        
        // Create memory region at base address 0x80000000 like clean_hello_vm
        let region = MemoryRegion::new(memory, 0x80000000, size_bytes as usize, 7);
        region.map_to_vm()
            .map_err(|_| HypervisorError::MemoryMappingFailed("Failed to map memory to VM".to_string()))?;
        
        // Store the memory pointer and region for cleanup
        {
            let mut host_memory = self.host_memory.lock().unwrap();
            *host_memory = Some(memory as usize);
        }
        {
            let mut memory_region = self.memory_region.lock().unwrap();
            *memory_region = Some(region);
        }
        {
            let mut memory_mapped = self.memory_mapped.lock().unwrap();
            *memory_mapped = true;
        }
        
        Ok(())
    }

    fn map_memory(
        &self,
        gpa: GuestAddress,
        host_ptr: *mut u8,
        size: u64,
    ) -> Result<(), HypervisorError> {
        // Validate parameters
        if host_ptr.is_null() {
            return Err(HypervisorError::MemoryMappingFailed(
                "Host pointer cannot be null".to_string()
            ));
        }

        if size == 0 {
            return Err(HypervisorError::MemoryMappingFailed(
                "Size cannot be zero".to_string()
            ));
        }

        // Check alignment
        let required_alignment = if cfg!(target_arch = "aarch64") { 16384 } else { 4096 };
        if gpa.raw_value() % required_alignment != 0 {
            return Err(HypervisorError::MemoryMappingFailed(
                format!("Guest physical address must be aligned to {} bytes", required_alignment)
            ));
        }

        #[cfg(feature = "hvf-ffi")]
        {
            // Call actual hv_vm_map()
            let flags = ffi::HV_MEMORY_READ | ffi::HV_MEMORY_WRITE | ffi::HV_MEMORY_EXEC;
            ffi::map_memory(
                host_ptr as *const std::ffi::c_void,
                gpa.raw_value(),
                size as usize,
                flags,
            ).map_err(|code| {
                hvf_error_to_hypervisor_error(code as i32, "Memory mapping")
            })?;
        }
        #[cfg(not(feature = "hvf-ffi"))]
        {
            // Stub implementation for non-HVF builds
        }
        
        Ok(())
    }

    fn guest_memory(&self) -> &dyn GuestMemory {
        &self.guest_memory
    }

    fn unmap_memory(&self, _gpa: GuestAddress, size: u64) -> Result<(), HypervisorError> {
        // Validate parameters
        if size == 0 {
            return Err(HypervisorError::MemoryMappingFailed(
                "Size cannot be zero".to_string()
            ));
        }

        #[cfg(feature = "hvf-ffi")]
        {
            // Call actual hv_vm_unmap()
            ffi::unmap_memory(_gpa.raw_value(), size as usize).map_err(|code| {
                hvf_error_to_hypervisor_error(code as i32, "Memory unmapping")
            })?;
        }
        #[cfg(not(feature = "hvf-ffi"))]
        {
            // Stub implementation for non-HVF builds
        }
        
        Ok(())
    }

    fn create_vcpu(&self, id: VcpuId) -> Result<Self::Vcpu, HypervisorError> {
        let vcpu_id = id.0;
        
        // Check if memory has been set up first
        {
            let memory_mapped = self.memory_mapped.lock().unwrap();
            if !*memory_mapped {
                return Err(HypervisorError::VcpuCreationFailed(
                    "Memory must be configured before creating vCPUs".to_string()
                ));
            }
        }
        
        // Check if vCPU already exists
        {
            let vcpus = self.vcpus.lock().unwrap();
            if vcpus.contains_key(&vcpu_id) {
                return Err(HypervisorError::VcpuCreationFailed(
                    format!("vCPU {} already exists", vcpu_id)
                ));
            }
        }

        // Create new vCPU
        let vcpu = HvfVcpu::new(id, self.vm_handle.unwrap_or(0))?;
        
        // Store in our collection
        {
            let mut vcpus = self.vcpus.lock().unwrap();
            vcpus.insert(vcpu_id, vcpu.clone());
        }

        Ok(vcpu)
    }

    fn destroy(self) -> Result<(), HypervisorError> {
        // Destroy all vCPUs first
        {
            let mut vcpus = self.vcpus.lock().unwrap();
            for (_, _vcpu) in vcpus.drain() {
                // vCPUs are destroyed automatically when dropped
            }
        }

        // Clean up memory using the working pattern
        {
            let mut host_memory = self.host_memory.lock().unwrap();
            if let Some(memory_addr) = host_memory.take() {
                free_guest_memory(memory_addr as *mut std::ffi::c_void);
            }
        }
        
        // Call actual hv_vm_destroy()
        let result = unsafe { ffi::hv_vm_destroy() };
        if result != 0 {
            return Err(hvf_error_to_hypervisor_error(result, "VM destruction"));
        }
        
        Ok(())
    }
}

impl Drop for HvfVm {
    fn drop(&mut self) {
        // Ensure cleanup happens even if destroy() wasn't called
        if self.vm_handle.is_some() {
            // Clean up host memory using the working pattern
            let mut host_memory = self.host_memory.lock().unwrap();
            if let Some(memory_addr) = host_memory.take() {
                free_guest_memory(memory_addr as *mut std::ffi::c_void);
            }
            let _ = unsafe { ffi::hv_vm_destroy() }; // Ignore errors in drop
        }
    }
}