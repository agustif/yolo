//! HVF Guest Memory implementation

use crate::hvf::memory::setup::MemoryRegion;
use crab_types::{GuestMemory, MemoryError, GuestAddress};
use std::sync::{Arc, Mutex};

/// HVF implementation of GuestMemory trait
pub struct HvfGuestMemory {
    host_memory: Arc<Mutex<Option<usize>>>,
    memory_size: Arc<Mutex<u64>>,
    base_address: GuestAddress,
}

impl HvfGuestMemory {
    /// Create new HVF guest memory instance
    pub fn new(
        host_memory: Arc<Mutex<Option<usize>>>, 
        memory_size: Arc<Mutex<u64>>, 
        base_address: GuestAddress
    ) -> Self {
        Self {
            host_memory,
            memory_size,
            base_address,
        }
    }
}

impl GuestMemory for HvfGuestMemory {
    fn read(&self, addr: GuestAddress, data: &mut [u8]) -> Result<(), MemoryError> {
        let host_memory = self.host_memory.lock().unwrap();
        let memory_size = *self.memory_size.lock().unwrap();
        
        if let Some(host_addr) = *host_memory {
            let offset = addr.raw_value().checked_sub(self.base_address.raw_value())
                .ok_or_else(|| MemoryError::InvalidAddress(addr.raw_value()))?;
            
            if offset + data.len() as u64 > memory_size {
                return Err(MemoryError::OutOfBounds { 
                    addr: addr.raw_value(), 
                    size: data.len() as u64, 
                    limit: memory_size 
                });
            }
            
            unsafe {
                let src_ptr = (host_addr as *const u8).add(offset as usize);
                std::ptr::copy_nonoverlapping(src_ptr, data.as_mut_ptr(), data.len());
            }
            
            Ok(())
        } else {
            Err(MemoryError::InvalidAddress(addr.raw_value()))
        }
    }

    fn write(&self, addr: GuestAddress, data: &[u8]) -> Result<(), MemoryError> {
        let host_memory = self.host_memory.lock().unwrap();
        let memory_size = *self.memory_size.lock().unwrap();
        
        if let Some(host_addr) = *host_memory {
            let offset = addr.raw_value().checked_sub(self.base_address.raw_value())
                .ok_or_else(|| MemoryError::InvalidAddress(addr.raw_value()))?;
            
            if offset + data.len() as u64 > memory_size {
                return Err(MemoryError::OutOfBounds { 
                    addr: addr.raw_value(), 
                    size: data.len() as u64, 
                    limit: memory_size 
                });
            }
            
            unsafe {
                let dest_ptr = (host_addr as *mut u8).add(offset as usize);
                std::ptr::copy_nonoverlapping(data.as_ptr(), dest_ptr, data.len());
            }
            
            Ok(())
        } else {
            Err(MemoryError::InvalidAddress(addr.raw_value()))
        }
    }



    fn base_address(&self) -> GuestAddress {
        self.base_address
    }

    fn size(&self) -> u64 {
        *self.memory_size.lock().unwrap()
    }

    fn is_valid_range(&self, addr: GuestAddress, size: u64) -> bool {
        let memory_size = *self.memory_size.lock().unwrap();
        if let Some(offset) = addr.raw_value().checked_sub(self.base_address.raw_value()) {
            offset + size <= memory_size
        } else {
            false
        }
    }

    unsafe fn as_ptr(&self) -> *mut u8 {
        let host_memory = self.host_memory.lock().unwrap();
        host_memory.map(|addr| addr as *mut u8).unwrap_or(std::ptr::null_mut())
    }
}