//! Hypervisor capability detection and system support validation
//!
//! Provides runtime detection of hypervisor availability, architecture support,
//! and platform-specific requirements validation.

use crab_types::{HypervisorError, HypervisorCapabilities, Architecture};
use std::process::Command;

/// Backend type for hypervisor implementations
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendType {
    /// Apple Hypervisor Framework via direct FFI
    HvfFfi,
    /// Apple Hypervisor Framework via hv crate
    HvfSafe,
    /// Linux KVM backend
    Kvm,
    /// Mock backend for testing
    Mock,
    /// Unknown or uninitialized backend
    Unknown,
}

impl std::fmt::Display for BackendType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BackendType::HvfFfi => write!(f, "HVF-FFI"),
            BackendType::HvfSafe => write!(f, "HVF-Safe"),
            BackendType::Kvm => write!(f, "KVM"),
            BackendType::Mock => write!(f, "Mock"),
            BackendType::Unknown => write!(f, "Unknown"),
        }
    }
}

/// Extended hypervisor capabilities with backend information
#[derive(Debug, Clone)]
pub struct ExtendedCapabilities {
    pub base: HypervisorCapabilities,
    pub backend_type: BackendType,
    pub architecture: Architecture,
    pub version_info: Option<String>,
}

/// Check if this architecture supports hypervisor features
fn supports_hypervisor(arch: Architecture) -> bool {
    matches!(arch, Architecture::X86_64 | Architecture::AArch64)
}

/// Check if any hypervisor backend is available
pub fn check_hypervisor_support() -> Result<ExtendedCapabilities, HypervisorError> {
    let arch = Architecture::current();
    
    if !supports_hypervisor(arch) {
        return Err(HypervisorError::NotAvailable);
    }

    // Try backends in order of preference
    #[cfg(target_os = "macos")]
    {
        if let Ok(caps) = check_hvf_support() {
            return Ok(caps);
        }
    }

    #[cfg(target_os = "linux")]
    {
        if let Ok(caps) = check_kvm_support() {
            return Ok(caps);
        }
    }

    Err(HypervisorError::NotAvailable)
}

/// Check Apple Hypervisor Framework availability
#[cfg(target_os = "macos")]
pub fn check_hvf_support() -> Result<ExtendedCapabilities, HypervisorError> {
    // Check kernel support via sysctl
    if !check_kernel_hv_support()? {
        return Err(HypervisorError::NotAvailable);
    }

    // Check architecture-specific requirements
    let arch = Architecture::current();
    let (max_vcpus, max_memory_gb) = match arch {
        Architecture::X86_64 => (64, 128), // Intel VMX limits
        Architecture::AArch64 => (8, 64),  // Apple Silicon limits (conservative)
    };

    Ok(ExtendedCapabilities {
        base: HypervisorCapabilities {
            max_vcpus,
            max_memory_gb,
            supports_64bit: true,
            supports_nested: arch == Architecture::X86_64,
        },
        backend_type: BackendType::HvfFfi,
        architecture: arch,
        version_info: get_macos_version(),
    })
}

/// Check KVM availability on Linux
#[cfg(target_os = "linux")]
pub fn check_kvm_support() -> Result<ExtendedCapabilities, HypervisorError> {
    use std::fs;
    
    // Check if /dev/kvm exists and is accessible
    if !std::path::Path::new("/dev/kvm").exists() {
        return Err(HypervisorError::NotAvailable);
    }

    // Try to read KVM version
    let version_info = fs::read_to_string("/sys/module/kvm/version")
        .ok()
        .map(|s| s.trim().to_string());

    let arch = Architecture::current();
    let (max_vcpus, max_memory_gb) = match arch {
        Architecture::X86_64 => (288, 512), // KVM x86_64 limits
        Architecture::AArch64 => (256, 256), // KVM ARM64 limits
    };

    Ok(ExtendedCapabilities {
        base: HypervisorCapabilities {
            max_vcpus,
            max_memory_gb,
            supports_64bit: true,
            supports_nested: check_kvm_nested_support(),
        },
        backend_type: BackendType::Kvm,
        architecture: arch,
        version_info,
    })
}

/// Check kernel hypervisor support via sysctl
#[cfg(target_os = "macos")]
fn check_kernel_hv_support() -> Result<bool, HypervisorError> {
    let output = Command::new("sysctl")
        .arg("-n")
        .arg("kern.hv_support")
        .output()
        .map_err(|e| HypervisorError::ExecutionFailed(format!("Failed to run sysctl: {}", e)))?;

    if !output.status.success() {
        return Err(HypervisorError::ExecutionFailed("sysctl kern.hv_support failed".to_string()));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let hv_support = stdout.trim() == "1";
    
    Ok(hv_support)
}

/// Get macOS version information
#[cfg(target_os = "macos")]
fn get_macos_version() -> Option<String> {
    Command::new("sw_vers")
        .arg("-productVersion")
        .output()
        .ok()
        .and_then(|output| {
            if output.status.success() {
                Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
            } else {
                None
            }
        })
}

/// Check KVM nested virtualization support
#[cfg(target_os = "linux")]
fn check_kvm_nested_support() -> bool {
    use std::fs;
    
    // Check Intel nested support
    if let Ok(content) = fs::read_to_string("/sys/module/kvm_intel/parameters/nested") {
        if content.trim() == "Y" || content.trim() == "1" {
            return true;
        }
    }
    
    // Check AMD nested support
    if let Ok(content) = fs::read_to_string("/sys/module/kvm_amd/parameters/nested") {
        if content.trim() == "Y" || content.trim() == "1" {
            return true;
        }
    }
    
    false
}

/// Validate entitlements for macOS hypervisor access
#[cfg(target_os = "macos")]
pub fn check_entitlements() -> Result<(), HypervisorError> {
    // Note: This is a runtime check that may not be completely reliable
    // The definitive check happens when actually trying to create a VM
    
    let output = Command::new("codesign")
        .arg("-d")
        .arg("--entitlements")
        .arg("-")
        .arg(std::env::current_exe().map_err(|e| {
            HypervisorError::ExecutionFailed(format!("Failed to get current executable: {}", e))
        })?)
        .output();

    match output {
        Ok(result) if result.status.success() => {
            let stdout = String::from_utf8_lossy(&result.stdout);
            if stdout.contains("com.apple.security.hypervisor") {
                Ok(())
            } else {
                Err(HypervisorError::NotAvailable)
            }
        }
        Ok(_) => Err(HypervisorError::NotAvailable),
        Err(e) => Err(HypervisorError::ExecutionFailed(format!("Entitlement check failed: {}", e))),
    }
}

/// Check if the current process has sufficient privileges
pub fn check_privileges() -> Result<(), HypervisorError> {
    #[cfg(unix)]
    {
        // Check if we can access hypervisor devices
        #[cfg(target_os = "macos")]
        {
            // On macOS, hypervisor access is controlled by entitlements
            // rather than traditional Unix permissions
            check_entitlements()
        }
        
        #[cfg(target_os = "linux")]
        {
            // Check /dev/kvm accessibility
            match std::fs::metadata("/dev/kvm") {
                Ok(_metadata) => {
                    // If we can read metadata, assume we have access
                    // More detailed permission checking would require attempting to open the device
                    Ok(())
                }
                Err(e) => Err(HypervisorError::ExecutionFailed(format!("Cannot access /dev/kvm: {}", e))),
            }
        }
    }
    
    #[cfg(not(unix))]
    {
        Err(HypervisorError::NotAvailable)
    }
}

/// Get detailed capability information for a specific backend
pub fn get_backend_capabilities(backend: BackendType) -> Result<ExtendedCapabilities, HypervisorError> {
    match backend {
        #[cfg(target_os = "macos")]
        BackendType::HvfFfi | BackendType::HvfSafe => check_hvf_support(),
        
        #[cfg(target_os = "linux")]
        BackendType::Kvm => check_kvm_support(),
        
        BackendType::Mock => Ok(ExtendedCapabilities {
            base: HypervisorCapabilities {
                max_vcpus: 1,
                max_memory_gb: 1,
                supports_64bit: true,
                supports_nested: false,
            },
            backend_type: BackendType::Mock,
            architecture: Architecture::current(),
            version_info: Some("mock-1.0.0".to_string()),
        }),
        
        _ => Err(HypervisorError::NotAvailable),
    }
}