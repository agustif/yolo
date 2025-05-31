//! Mock hypervisor backend for testing
//!
//! Provides a fake hypervisor implementation that simulates hypervisor operations
//! without requiring actual hypervisor support. Useful for testing and development.

use crab_types::{Hypervisor, VirtualMachine, VirtualCpu, HypervisorError, HypervisorCapabilities, GuestAddress, VcpuId, CpuRegister, VmExit};
use std::sync::{Arc, Mutex};
use std::collections::HashMap;

/// Mock hypervisor implementation
#[derive(Debug, Clone)]
pub struct MockHypervisor {
    capabilities: HypervisorCapabilities,
}

/// Mock VM implementation
#[derive(Debug, Clone)]
pub struct MockVm {
    memory_size: Arc<Mutex<u64>>,
    memory_mappings: Arc<Mutex<Vec<(GuestAddress, u64)>>>,
    vcpus: Arc<Mutex<HashMap<u32, MockVcpu>>>,
    destroyed: Arc<Mutex<bool>>,
}

/// Mock vCPU implementation
#[derive(Debug, Clone)]
pub struct MockVcpu {
    id: VcpuId,
    registers: Arc<Mutex<HashMap<CpuRegister, u64>>>,
    run_count: Arc<Mutex<u32>>,
    halted: Arc<Mutex<bool>>,
}

impl MockHypervisor {
    /// Create a new mock hypervisor
    pub fn new() -> Result<Self, HypervisorError> {
        Ok(Self {
            capabilities: HypervisorCapabilities {
                max_vcpus: 16,
                max_memory_gb: 8,
                supports_64bit: true,
                supports_nested: false,
            },
        })
    }
}

impl Hypervisor for MockHypervisor {
    type Vm = MockVm;

    fn create_vm(&self) -> Result<Self::Vm, HypervisorError> {
        Ok(MockVm {
            memory_size: Arc::new(Mutex::new(0)),
            memory_mappings: Arc::new(Mutex::new(Vec::new())),
            vcpus: Arc::new(Mutex::new(HashMap::new())),
            destroyed: Arc::new(Mutex::new(false)),
        })
    }

    fn is_available() -> bool {
        true // Mock is always available
    }

    fn capabilities(&self) -> HypervisorCapabilities {
        self.capabilities.clone()
    }
}

impl MockVm {
    /// Check if VM is destroyed
    pub fn is_destroyed(&self) -> bool {
        *self.destroyed.lock().unwrap()
    }

    /// Get current memory size
    pub fn get_memory_size(&self) -> u64 {
        *self.memory_size.lock().unwrap()
    }

    /// Get number of memory mappings
    pub fn mapping_count(&self) -> usize {
        self.memory_mappings.lock().unwrap().len()
    }
}

impl VirtualMachine for MockVm {
    type Vcpu = MockVcpu;

    fn set_memory_size(&self, size_bytes: u64) -> Result<(), HypervisorError> {
        if *self.destroyed.lock().unwrap() {
            return Err(HypervisorError::VmCreationFailed("VM is destroyed".to_string()));
        }

        let mut memory_size = self.memory_size.lock().unwrap();
        *memory_size = size_bytes;
        Ok(())
    }

    fn map_memory(&self, gpa: GuestAddress, _host_ptr: *mut u8, size: u64) -> Result<(), HypervisorError> {
        if *self.destroyed.lock().unwrap() {
            return Err(HypervisorError::MemoryMappingFailed("VM is destroyed".to_string()));
        }

        let mut mappings = self.memory_mappings.lock().unwrap();
        mappings.push((gpa, size));
        Ok(())
    }

    fn unmap_memory(&self, gpa: GuestAddress, size: u64) -> Result<(), HypervisorError> {
        if *self.destroyed.lock().unwrap() {
            return Err(HypervisorError::MemoryMappingFailed("VM is destroyed".to_string()));
        }

        let mut mappings = self.memory_mappings.lock().unwrap();
        mappings.retain(|(addr, mapped_size)| addr != &gpa || mapped_size != &size);
        Ok(())
    }

    fn create_vcpu(&self, id: VcpuId) -> Result<Self::Vcpu, HypervisorError> {
        if *self.destroyed.lock().unwrap() {
            return Err(HypervisorError::VcpuCreationFailed("VM is destroyed".to_string()));
        }

        let mut vcpus = self.vcpus.lock().unwrap();
        if vcpus.contains_key(&id.0) {
            return Err(HypervisorError::VcpuCreationFailed(format!("vCPU {} already exists", id.0)));
        }

        let vcpu = MockVcpu {
            id,
            registers: Arc::new(Mutex::new(HashMap::new())),
            run_count: Arc::new(Mutex::new(0)),
            halted: Arc::new(Mutex::new(false)),
        };

        vcpus.insert(id.0, vcpu.clone());
        Ok(vcpu)
    }

    fn destroy(self) -> Result<(), HypervisorError> {
        let mut destroyed = self.destroyed.lock().unwrap();
        *destroyed = true;
        Ok(())
    }
}

impl MockVcpu {
    /// Get the number of times run() was called
    pub fn run_count(&self) -> u32 {
        *self.run_count.lock().unwrap()
    }

    /// Check if vCPU is halted
    pub fn is_halted(&self) -> bool {
        *self.halted.lock().unwrap()
    }

    /// Set halt state
    pub fn set_halted(&self, halted: bool) {
        *self.halted.lock().unwrap() = halted;
    }
}

impl VirtualCpu for MockVcpu {
    fn set_register(&self, reg: CpuRegister, value: u64) -> Result<(), HypervisorError> {
        let mut registers = self.registers.lock().unwrap();
        registers.insert(reg, value);
        Ok(())
    }

    fn get_register(&self, reg: CpuRegister) -> Result<u64, HypervisorError> {
        let registers = self.registers.lock().unwrap();
        Ok(registers.get(&reg).copied().unwrap_or(0))
    }

    fn run(&self) -> Result<VmExit, HypervisorError> {
        let mut count = self.run_count.lock().unwrap();
        *count += 1;

        // Simulate different exit conditions based on run count
        match *count {
            1 => Ok(VmExit::MemoryAccess {
                gpa: GuestAddress(0x1000),
                is_write: false,
                data_size: 4,
                data: None,
            }),
            2 => Ok(VmExit::Interrupt { vector: 32 }),
            _ => {
                if *self.halted.lock().unwrap() {
                    Ok(VmExit::Halt)
                } else {
                    Ok(VmExit::Shutdown)
                }
            }
        }
    }

    fn id(&self) -> VcpuId {
        self.id
    }

    fn inject_interrupt(&self, _vector: u32) -> Result<(), HypervisorError> {
        // Mock implementation always succeeds
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mock_hypervisor_creation() {
        let hypervisor = MockHypervisor::new().unwrap();
        assert!(MockHypervisor::is_available());
        assert_eq!(hypervisor.capabilities().max_vcpus, 16);
    }

    #[test]
    fn test_mock_vm_lifecycle() {
        let hypervisor = MockHypervisor::new().unwrap();
        let vm = hypervisor.create_vm().unwrap();
        
        assert!(!vm.is_destroyed());
        assert_eq!(vm.get_memory_size(), 0);
        
        vm.set_memory_size(1024 * 1024).unwrap();
        assert_eq!(vm.get_memory_size(), 1024 * 1024);
        
        let vm_clone = vm.clone();
        vm.destroy().unwrap();
        assert!(vm_clone.is_destroyed());
    }

    #[test]
    fn test_mock_vcpu_operations() {
        let hypervisor = MockHypervisor::new().unwrap();
        let vm = hypervisor.create_vm().unwrap();
        let vcpu = vm.create_vcpu(VcpuId(0)).unwrap();
        
        assert_eq!(vcpu.id(), VcpuId(0));
        assert_eq!(vcpu.run_count(), 0);
        
        // Test register operations
        vcpu.set_register(CpuRegister::InstructionPointer, 0x1000).unwrap();
        let ip = vcpu.get_register(CpuRegister::InstructionPointer).unwrap();
        assert_eq!(ip, 0x1000);
        
        // Test run operations
        let exit1 = vcpu.run().unwrap();
        assert_eq!(vcpu.run_count(), 1);
        assert!(matches!(exit1, VmExit::MemoryAccess { .. }));
        
        let exit2 = vcpu.run().unwrap();
        assert_eq!(vcpu.run_count(), 2);
        assert!(matches!(exit2, VmExit::Interrupt { .. }));
    }
}