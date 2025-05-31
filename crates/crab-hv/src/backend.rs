//! Backend selection and dispatch for hypervisor implementations
//!
//! Provides zero-cost abstraction over multiple hypervisor backends using
//! enum_dispatch for compile-time backend selection.

use crab_types::{HypervisorError, Hypervisor, VirtualMachine, VirtualCpu};
use crate::capability::BackendType;
use enum_dispatch::enum_dispatch;

/// Hypervisor backend dispatcher using enum_dispatch for zero-cost abstraction
#[enum_dispatch(Hypervisor)]
pub enum HypervisorImpl {
    #[cfg(feature = "hvf-ffi")]
    HvfFfi(crate::hvf::HvfHypervisor),
    
    #[cfg(feature = "hvf-safe")]
    HvfSafe(crate::hvf::HvfHypervisor),
    
    #[cfg(feature = "kvm")]
    Kvm(crate::kvm::KvmHypervisor),
    
    #[cfg(feature = "mock")]
    Mock(crate::mock::MockHypervisor),
}

/// VM backend dispatcher
#[enum_dispatch(VirtualMachine)]
pub enum VmImpl {
    #[cfg(feature = "hvf-ffi")]
    HvfFfi(crate::hvf::HvfVm),
    
    #[cfg(feature = "hvf-safe")]
    HvfSafe(crate::hvf::HvfVm),
    
    #[cfg(feature = "kvm")]
    Kvm(crate::kvm::KvmVm),
    
    #[cfg(feature = "mock")]
    Mock(crate::mock::MockVm),
}

/// vCPU backend dispatcher
#[enum_dispatch(VirtualCpu)]
pub enum VcpuImpl {
    #[cfg(feature = "hvf-ffi")]
    HvfFfi(crate::hvf::HvfVcpu),
    
    #[cfg(feature = "hvf-safe")]
    HvfSafe(crate::hvf::HvfVcpu),
    
    #[cfg(feature = "kvm")]
    Kvm(crate::kvm::KvmVcpu),
    
    #[cfg(feature = "mock")]
    Mock(crate::mock::MockVcpu),
}

/// Create a hypervisor instance using the best available backend
pub fn create_hypervisor() -> Result<HypervisorImpl, HypervisorError> {
    create_hypervisor_with_preference(&[
        BackendType::HvfFfi,
        BackendType::HvfSafe,
        BackendType::Kvm,
        BackendType::Mock,
    ])
}

/// Create a hypervisor with specific backend preference order
pub fn create_hypervisor_with_preference(backends: &[BackendType]) -> Result<HypervisorImpl, HypervisorError> {
    for &backend in backends {
        if let Ok(hypervisor) = try_create_backend(backend) {
            return Ok(hypervisor);
        }
    }
    
    Err(HypervisorError::NotAvailable)
}

/// Try to create a specific backend
fn try_create_backend(backend: BackendType) -> Result<HypervisorImpl, HypervisorError> {
    match backend {
        #[cfg(feature = "hvf-ffi")]
        BackendType::HvfFfi => {
            if is_backend_available(backend) {
                crate::hvf::HvfHypervisor::new().map(HypervisorImpl::HvfFfi)
            } else {
                Err(HypervisorError::NotAvailable)
            }
        }
        
        #[cfg(feature = "hvf-safe")]
        BackendType::HvfSafe => {
            if is_backend_available(backend) {
                crate::hvf::HvfHypervisor::new().map(HypervisorImpl::HvfSafe)
            } else {
                Err(HypervisorError::NotAvailable)
            }
        }
        
        #[cfg(feature = "kvm")]
        BackendType::Kvm => {
            if is_backend_available(backend) {
                crate::kvm::KvmHypervisor::new().map(HypervisorImpl::Kvm)
            } else {
                Err(HypervisorError::NotAvailable)
            }
        }
        
        #[cfg(feature = "mock")]
        BackendType::Mock => {
            crate::mock::MockHypervisor::new().map(HypervisorImpl::Mock)
        }
        
        _ => Err(HypervisorError::NotAvailable),
    }
}

/// Check if a specific backend is available on this system
pub fn is_backend_available(backend: BackendType) -> bool {
    match crate::capability::get_backend_capabilities(backend) {
        Ok(_) => true,
        Err(_) => false,
    }
}

/// Get the best available backend for this system
pub fn get_best_backend() -> BackendType {
    let preference_order = [
        BackendType::HvfFfi,
        BackendType::HvfSafe,
        BackendType::Kvm,
        BackendType::Mock,
    ];
    
    for backend in preference_order {
        if is_backend_available(backend) {
            return backend;
        }
    }
    
    BackendType::Unknown
}

/// List all available backends on this system
pub fn list_available_backends() -> Vec<BackendType> {
    let all_backends = [
        BackendType::HvfFfi,
        BackendType::HvfSafe,
        BackendType::Kvm,
        BackendType::Mock,
    ];
    
    all_backends
        .into_iter()
        .filter(|&backend| is_backend_available(backend))
        .collect()
}

/// Create a hypervisor for a specific backend type
pub fn create_specific_hypervisor(backend: BackendType) -> Result<HypervisorImpl, HypervisorError> {
    try_create_backend(backend)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_backend_detection() {
        let available = list_available_backends();
        assert!(!available.is_empty(), "At least mock backend should be available");
    }

    #[test]
    fn test_best_backend_selection() {
        let best = get_best_backend();
        assert_ne!(best, BackendType::Unknown, "Should find at least one backend");
    }

    #[test]
    #[cfg(feature = "mock")]
    fn test_mock_backend_creation() {
        let hypervisor = create_specific_hypervisor(BackendType::Mock);
        assert!(hypervisor.is_ok(), "Mock backend should always be available");
    }
}