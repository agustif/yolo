//! VM lifecycle management and builder API
//!
//! Provides the main VirtualMachine API with builder pattern for configuration
//! and lifecycle management for VM instances running any guest OS or workload.

pub mod builder;
pub mod config;
pub mod handle;
pub mod lifecycle;
pub mod metrics;

pub use builder::VmBuilder;
pub use config::{BootConfig, DeviceConfig, VmConfig};
pub use handle::VmHandle;
pub use lifecycle::VmLifecycle;

use crate::executor::ExecutionResult;
use crate::vm::metrics::VmRuntimeMetrics;
use crab_types::{CrabError, CrabResult};
use std::path::Path;
use std::sync::Arc;
use tracing;

/// Main VirtualMachine API for production VMM
///
/// Provides a high-level interface for creating, configuring, and managing
/// virtual machines with support for any guest OS, container images, or workloads.
/// Offers hardware-level isolation with container-like performance and API.
pub struct VirtualMachine {
    config: VmConfig,
    handle: Option<VmHandle>,
    metrics: Option<Arc<VmRuntimeMetrics>>,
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
    ///     .image("alpine:latest")  // Container image
    ///     .build()?;
    ///
    /// // Or with custom kernel
    /// let vm = VirtualMachine::builder()
    ///     .memory(512_000_000)
    ///     .kernel("vmlinux")
    ///     .initrd("initrd.img")
    ///     .build()?;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn builder() -> VmBuilder {
        VmBuilder::new()
    }

    /// Build the VirtualMachine instance
    ///
    /// # Returns
    /// Configured VirtualMachine ready to start
    ///
    /// # Errors
    /// Returns error if configuration is invalid
    pub fn build(self) -> CrabResult<VirtualMachine> {
        self.config.validate().map_err(|e| {
            CrabError::Configuration(crab_types::ConfigurationError::MissingField(e))
        })?;

        Ok(VirtualMachine {
            config: self.config.clone(),
            handle: None,
            metrics: self.metrics.clone(),
        })
    }

    /// Execute a command in the VM
    ///
    /// # Arguments
    /// * `command` - Command and arguments to execute
    /// * `args` - Optional command arguments
    ///
    /// # Returns
    /// Execution result with stdout, stderr, and exit code
    pub fn exec(&self, command: &[&str]) -> CrabResult<ExecutionResult> {
        let cmd_str = command.join(" ");
        tracing::info!("Executing command in VM {}: {}", self.config.name, cmd_str);
        let handle = self.handle.as_ref().ok_or(CrabError::VmNotRunning)?;

        handle.execute_command(&cmd_str)
    }



    /// Execute a shell command in the VM (convenience method)
    ///
    /// # Arguments  
    /// * `command` - Shell command to execute
    ///
    /// # Returns
    /// Execution result with stdout, stderr, and exit code
    pub fn exec_shell(&self, command: &str) -> CrabResult<ExecutionResult> {
        self.exec(&["sh", "-c", command])
    }

    /// Load and run a container image in the VM
    ///
    /// # Arguments
    /// * `image` - Container image reference (e.g., "alpine:latest", "ubuntu:22.04")
    /// * `cmd` - Optional command to run (defaults to image entrypoint)
    ///
    /// # Returns
    /// Execution result after container execution
    pub fn run_image(&self, image: &str, cmd: Option<&[&str]>) -> CrabResult<ExecutionResult> {
        tracing::info!(
            "Running container image {} in VM: {}",
            image,
            self.config.name
        );
        // TODO: Implement OCI image loading and execution
        let handle = self.handle.as_ref().ok_or(CrabError::VmNotRunning)?;

        let command = match cmd {
            Some(args) => args.join(" "),
            None => format!("# Would run container image: {}", image),
        };
        handle.execute_command(&command)
    }

    /// Start the VM and boot the guest OS/image
    pub fn start(&mut self) -> CrabResult<()> {
        if self.handle.is_some() {
            return Err(CrabError::VmAlreadyRunning);
        }

        tracing::info!("Starting VM with guest OS: {}", self.config.name);
        let mut handle = match self.metrics.clone() {
            Some(metrics) => VmHandle::new(&self.config, metrics)?,
            None => {
                return Err(CrabError::InvalidConfiguration(
                    "Metrics not provided to VM builder".into(),
                ))
            }
        };
        handle.boot()?;
        self.handle = Some(handle);
        Ok(())
    }

    /// Stop the VM gracefully
    pub fn stop(&mut self) -> CrabResult<()> {
        if let Some(handle) = self.handle.take() {
            tracing::info!("Stopping VM: {}", handle.config().name);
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
        let handle = self.handle.as_ref().ok_or(CrabError::VmNotRunning)?;

        handle.metrics()
    }

    /// Attach a volume to the running VM
    ///
    /// # Arguments
    /// * `host_path` - Path on host filesystem
    /// * `guest_path` - Mount point in guest
    /// * `readonly` - Whether volume should be read-only
    pub fn attach_volume(
        &mut self,
        host_path: &str,
        guest_path: &str,
        readonly: bool,
    ) -> CrabResult<()> {
        tracing::info!(
            "Attaching volume {}:{} (ro={})",
            host_path,
            guest_path,
            readonly
        );
        // TODO: Implement volume attachment
        Ok(())
    }

    /// Get console output from the VM
    pub fn console_output(&self) -> CrabResult<String> {
        let handle = self.handle.as_ref().ok_or(CrabError::VmNotRunning)?;

        // TODO: Implement console output capture
        Ok(String::from("Console output not yet implemented"))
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
