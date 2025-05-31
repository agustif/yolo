//! HVF trait implementations for crab-types abstractions

pub mod hypervisor;
pub mod vm;
pub mod vcpu;

// Re-export main trait implementations
pub use hypervisor::HvfHypervisor;
pub use vm::HvfVm;
pub use vcpu::HvfVcpu;