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
