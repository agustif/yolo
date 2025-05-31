//! HVF memory management and guest memory implementations

pub mod guest_memory;
pub mod setup;

// Re-export main types and functions
pub use guest_memory::HvfGuestMemory;
pub use setup::{
    MemoryRegion, allocate_guest_memory, free_guest_memory,
    create_simple_layout, setup_simple_vm_memory, write_guest_code,
    write_halt_instruction, layout
};