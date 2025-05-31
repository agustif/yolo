//! VMM macro definitions
//!
//! Provides utility macros to reduce boilerplate and enforce patterns
//! across the VMM codebase.

pub mod exit_handler;
pub mod guest_mem;
pub mod hypercall;
pub mod profiling;
pub mod virtio;
pub mod vmm_main;

// Re-export all macros for convenient use
pub use exit_handler::*;
pub use guest_mem::*;
pub use hypercall::*;
pub use profiling::*;
pub use virtio::*;
pub use vmm_main::*;
