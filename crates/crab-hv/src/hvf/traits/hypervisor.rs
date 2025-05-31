//! Apple Hypervisor Framework hypervisor implementation

use crab_types::{Hypervisor, HypervisorError, HypervisorCapabilities};
use crate::hvf::HvfVm;

/// Apple Hypervisor Framework hypervisor implementation
pub struct HvfHypervisor {
    capabilities: HypervisorCapabilities,
}

impl HvfHypervisor {
    /// Create a new HVF hypervisor instance
    pub fn new() -> Result<Self, HypervisorError> {
        // Check if HVF is available
        if !Self::is_available() {
            return Err(HypervisorError::NotAvailable);
        }

        // Get system capabilities
        let capabilities = Self::detect_capabilities()?;

        Ok(Self { capabilities })
    }

    /// Detect system capabilities
    fn detect_capabilities() -> Result<HypervisorCapabilities, HypervisorError> {
        let arch = crab_types::Architecture::current();
        
        let (max_vcpus, max_memory_gb) = match arch {
            crab_types::Architecture::X86_64 => (64, 128), // Intel VMX limits
            crab_types::Architecture::AArch64 => (8, 64),  // Apple Silicon limits
        };

        Ok(HypervisorCapabilities {
            max_vcpus,
            max_memory_gb,
            supports_64bit: true,
            supports_nested: arch == crab_types::Architecture::X86_64,
        })
    }
}

impl Hypervisor for HvfHypervisor {
    type Vm = HvfVm;

    fn create_vm(&self) -> Result<Self::Vm, HypervisorError> {
        HvfVm::new()
    }

    fn is_available() -> bool {
        #[cfg(target_os = "macos")]
        {
            // Check if we're on macOS and HVF is supported
            std::process::Command::new("sysctl")
                .arg("-n")
                .arg("kern.hv_support")
                .output()
                .map(|output| {
                    String::from_utf8_lossy(&output.stdout).trim() == "1"
                })
                .unwrap_or(false)
        }
        #[cfg(not(target_os = "macos"))]
        {
            false
        }
    }

    fn capabilities(&self) -> HypervisorCapabilities {
        self.capabilities.clone()
    }
}