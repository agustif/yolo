#![no_std]

//! Core types and traits for the Crab VMM
//! 
//! This crate provides the foundational types, traits, and constants
//! shared across all VMM components. It maintains no_std compatibility
//! for maximum portability.

extern crate alloc;

// Core trait definitions
pub mod traits;
pub use traits::*;

// Error types and result aliases
pub mod errors;
pub use errors::*;

// VM configuration and specification types
pub mod vm;
pub use vm::*;

// Device-related types and specifications
pub mod device;
pub use device::*;

// Shared constants and definitions
pub mod constants;
pub use constants::*;

// Architecture-specific types
pub mod arch;
pub use arch::*;

// VMM utility macros
pub mod macros;
pub use macros::*;

// Common result type for the VMM
pub type CrabResult<T> = core::result::Result<T, CrabError>;