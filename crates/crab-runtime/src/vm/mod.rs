//! VM lifecycle management and builder API
//!
//! Provides the main VirtualMachine API with builder pattern for configuration
//! and lifecycle management for VM instances.

pub mod builder;
pub mod config;
pub mod lifecycle;
pub mod handle;

pub use builder::VmBuilder;
pub use config::{VmConfig, BootConfig, DeviceConfig};
pub use lifecycle::VmLifecycle;
pub use handle::VmHandle;

use crab_types::{CrabResult, CrabError};
use crate::executor::ExecutionResult;
use std::path::Path;

/// Main VirtualMachine API for production VMM
///
/// Provides a high-level interface for creating, configuring, and managing
/// virtual machines with focus on secure code execution.
pub struct VirtualMachine {
    config: VmConfig,
    handle: Option<VmHandle>,
}

impl VirtualMachine {
    /// Create a new VM builder
    ///
    /// # Example
    /// ```rust
    /// use crab_runtime::VirtualMachine;
    /// 
    /// let vm = VirtualMachine::builder()
    ///     .memory(512_000_000)
    ///     .kernel("vmlinux")
    ///     .build()?;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn builder() -> VmBuilder {
        VmBuilder::new()
    }

    /// Execute Python code in the VM
    ///
    /// # Arguments
    /// * `code` - Python code to execute
    ///
    /// # Returns
    /// Execution result with stdout, stderr, and exit code
    pub fn execute_python(&self, code: &str) -> CrabResult<ExecutionResult> {
        let handle = self.handle.as_ref()
            .ok_or(CrabError::VmNotRunning)?;
        
        handle.execute_python(code)
    }

    /// Execute a shell command in the VM
    ///
    /// # Arguments  
    /// * `command` - Shell command to execute
    ///
    /// # Returns
    /// Execution result with stdout, stderr, and exit code
    pub fn execute_command(&self, command: &str) -> CrabResult<ExecutionResult> {
        let handle = self.handle.as_ref()
            .ok_or(CrabError::VmNotRunning)?;
            
        handle.execute_command(command)
    }

    /// Start the VM and boot the guest OS
    pub fn start(&mut self) -> CrabResult<()> {
        if self.handle.is_some() {
            return Err(CrabError::VmAlreadyRunning);
        }

        let handle = VmHandle::new(&self.config)?;
        handle.boot()?;
        self.handle = Some(handle);
        Ok(())
    }

    /// Stop the VM gracefully
    pub fn stop(&mut self) -> CrabResult<()> {
        if let Some(handle) = self.handle.take() {
            handle.shutdown()?;
        }
        Ok(())
    }

    /// Force destroy the VM
    pub fn destroy(&mut self) -> CrabResult<()> {
        if let Some(handle) = self.handle.take() {
            handle.destroy()?;
        }
        Ok(())
    }

    /// Check if VM is running
    pub fn is_running(&self) -> bool {
        self.handle.is_some()
    }

    /// Get VM configuration
    pub fn config(&self) -> &VmConfig {
        &self.config
    }

    /// Get VM metrics (if running)
    pub fn metrics(&self) -> CrabResult<VmMetrics> {
        let handle = self.handle.as_ref()
            .ok_or(CrabError::VmNotRunning)?;
        
        handle.metrics()
    }
}

impl Drop for VirtualMachine {
    /// Ensure VM is cleaned up on drop
    fn drop(&mut self) {
        let _ = self.destroy();
    }
}

/// VM runtime metrics
#[derive(Debug, Clone)]
pub struct VmMetrics {
    pub uptime_ms: u64,
    pub memory_usage: u64,
    pub cpu_usage_percent: f64,
    pub exit_count: u64,
    pub io_operations: u64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MB;

    #[test]
    fn test_vm_builder_api() {
        let vm = VirtualMachine::builder()
            .memory(512 * MB)
            .vcpus(1)
            .build()
            .expect("Should build VM");

        assert_eq!(vm.config().memory_size, 512 * MB);
        assert_eq!(vm.config().vcpu_count, 1);
        assert!(!vm.is_running());
    }

    #[test]
    fn test_vm_lifecycle() {
        let mut vm = VirtualMachine::builder()
            .memory(64 * MB)
            .build()
            .expect("Should build VM");

        assert!(!vm.is_running());
        
        // Note: In real tests, we'd mock the hypervisor
        // For now, just test the API structure
        assert!(vm.handle.is_none());
    }

    #[test]
    fn test_vm_metrics_api() {
        let vm = VirtualMachine::builder()
            .memory(128 * MB)
            .build()
            .expect("Should build VM");

        // Should fail when VM not running
        assert!(vm.metrics().is_err());
    }
}