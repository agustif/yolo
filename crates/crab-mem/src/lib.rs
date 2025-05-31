use anyhow::Result;
use vm_memory::{GuestAddress, GuestMemory as GuestMemoryTrait, GuestMemoryMmap};

pub struct GuestMemory(GuestMemoryMmap);

// Define constants for memory layout (can be adjusted based on recipe needs)
// MEM_SIZE is now passed as an argument, the const is not needed here
// const MEM_SIZE: u64 = 512 * 1024 * 1024; // Example: 512MB
const MEM_START_ADDR: GuestAddress = GuestAddress(0x80000000);

pub fn create_guest_memory(mem_size: u64) -> Result<GuestMemory> {
    let guest_mem = GuestMemoryMmap::from_ranges(&[(MEM_START_ADDR, mem_size as usize)])?;
    Ok(GuestMemory(guest_mem))
}

// Helper to get the underlying GuestMemoryMmap
impl std::ops::Deref for GuestMemory {
    type Target = GuestMemoryMmap;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl GuestMemory {
    /// Get a pointer to the host memory backing this guest memory
    ///
    /// # Safety
    /// The returned pointer is valid as long as this GuestMemory instance exists
    pub fn as_ptr(&self) -> *const u8 {
        // Get the first region's host address
        if let Some(region) = GuestMemoryTrait::iter(&self.0).next() {
            region.as_ptr() as *const u8
        } else {
            std::ptr::null()
        }
    }
}
