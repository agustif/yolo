//! VM builder pattern implementation
//!
//! Provides a fluent API for configuring virtual machines before creation.

use crate::vm::metrics::VmRuntimeMetrics;
use crate::vm::{BootConfig, DeviceConfig, VirtualMachine, VmConfig};
use crab_types::{CrabError, CrabResult};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Builder for configuring and creating VirtualMachine instances
///
/// Provides a fluent API for setting VM configuration options before
/// creating the actual VM instance.
#[derive(Debug, Clone)]
pub struct VmBuilder {
    config: VmConfig,
    metrics: Option<Arc<VmRuntimeMetrics>>,
}

impl VmBuilder {
    /// Create a new VM builder with default configuration
    pub fn new() -> Self {
        Self {
            config: VmConfig::default(),
            metrics: None,
        }
    }

    /// Set metrics for the VM
    ///
    /// # Arguments
    /// * `metrics` - Arc to VmRuntimeMetrics instance
    pub fn with_metrics(mut self, metrics: Arc<VmRuntimeMetrics>) -> Self {
        self.metrics = Some(metrics);
        self
    }

    /// Set memory size for the VM
    ///
    /// # Arguments
    /// * `size_bytes` - Memory size in bytes
    ///
    /// # Example
    /// ```rust
    /// use crab_runtime::{VirtualMachine, MB};
    ///
    /// let vm = VirtualMachine::builder()
    ///     .memory(512 * MB)
    ///     .build()?;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn memory(mut self, size_bytes: u64) -> Self {
        self.config.memory_size = size_bytes;
        self
    }

    /// Set number of vCPUs for the VM
    ///
    /// # Arguments
    /// * `count` - Number of virtual CPUs (1-64)
    pub fn vcpus(mut self, count: u32) -> Self {
        self.config.vcpu_count = count;
        self
    }

    /// Set kernel image path for the VM
    ///
    /// # Arguments
    /// * `path` - Path to kernel image (vmlinux, bzImage, etc.)
    pub fn kernel<P: AsRef<Path>>(mut self, path: P) -> Self {
        self.config.boot.kernel_path = Some(path.as_ref().to_path_buf());
        self
    }

    /// Set initrd/initramfs image path
    ///
    /// # Arguments
    /// * `path` - Path to initrd image
    pub fn initrd<P: AsRef<Path>>(mut self, path: P) -> Self {
        self.config.boot.initrd_path = Some(path.as_ref().to_path_buf());
        self
    }

    /// Set root filesystem image path
    ///
    /// # Arguments
    /// * `path` - Path to rootfs image (ext4, squashfs, etc.)
    pub fn rootfs<P: AsRef<Path>>(mut self, path: P) -> Self {
        self.config.boot.rootfs_path = Some(path.as_ref().to_path_buf());
        self
    }

    /// Set kernel command line arguments
    ///
    /// # Arguments
    /// * `cmdline` - Kernel command line string
    pub fn cmdline<S: Into<String>>(mut self, cmdline: S) -> Self {
        self.config.boot.cmdline = cmdline.into();
        self
    }

    /// Set VM name/identifier
    ///
    /// # Arguments
    /// * `name` - Unique name for this VM instance
    pub fn name<S: Into<String>>(mut self, name: S) -> Self {
        self.config.name = name.into();
        self
    }

    /// Enable console device for I/O
    pub fn with_console(mut self) -> Self {
        self.config.devices.console_enabled = true;
        self
    }

    /// Enable virtio-net networking
    pub fn with_network(mut self) -> Self {
        self.config.devices.network_enabled = true;
        self
    }

    /// Enable virtio-blk block device
    pub fn with_block_device<P: AsRef<Path>>(mut self, image_path: P) -> Self {
        self.config.devices.block_enabled = true;
        self.config.devices.block_image = Some(image_path.as_ref().to_path_buf());
        self
    }

    /// Enable virtio-rng random number generator
    pub fn with_random_device(mut self) -> Self {
        self.config.devices.rng_enabled = true;
        self
    }

    /// Set console output capture
    pub fn capture_console(mut self, enabled: bool) -> Self {
        self.config.devices.console_capture = enabled;
        self
    }

    /// Build the VirtualMachine instance
    ///
    /// # Returns
    /// Configured VirtualMachine ready to start
    ///
    /// # Errors
    /// Returns error if configuration is invalid
    pub fn build(self) -> CrabResult<VirtualMachine> {
        self.validate()?;

        let metrics = self.metrics.ok_or(CrabError::InvalidConfiguration(
            "Metrics not provided to VM builder".into(),
        ))?;

        Ok(VirtualMachine {
            config: self.config,
            handle: None,
            metrics: Some(metrics),
        })
    }

    /// Get current configuration (for testing)
    pub fn config(&self) -> &VmConfig {
        &self.config
    }

    /// Validate configuration before building
    fn validate(&self) -> CrabResult<()> {
        // Memory validation
        if self.config.memory_size == 0 {
            return Err(CrabError::InvalidConfiguration(
                "Memory size cannot be zero".to_string(),
            ));
        }

        // Ensure memory is 16KB aligned for Apple Silicon
        if self.config.memory_size % 16384 != 0 {
            return Err(CrabError::InvalidConfiguration(
                "Memory size must be 16KB aligned".to_string(),
            ));
        }

        // vCPU validation
        if self.config.vcpu_count == 0 {
            return Err(CrabError::InvalidConfiguration(
                "vCPU count cannot be zero".to_string(),
            ));
        }

        if self.config.vcpu_count > 64 {
            return Err(CrabError::InvalidConfiguration(
                "vCPU count cannot exceed 64".to_string(),
            ));
        }

        // Kernel validation
        if let Some(ref kernel_path) = self.config.boot.kernel_path {
            if !kernel_path.exists() {
                return Err(CrabError::InvalidConfiguration(format!(
                    "Kernel file does not exist: {}",
                    kernel_path.display()
                )));
            }
        }

        // Rootfs validation
        if let Some(ref rootfs_path) = self.config.boot.rootfs_path {
            if !rootfs_path.exists() {
                return Err(CrabError::InvalidConfiguration(format!(
                    "Rootfs file does not exist: {}",
                    rootfs_path.display()
                )));
            }
        }

        // Block device validation
        if self.config.devices.block_enabled {
            if let Some(ref block_path) = self.config.devices.block_image {
                if !block_path.exists() {
                    return Err(CrabError::InvalidConfiguration(format!(
                        "Block device image does not exist: {}",
                        block_path.display()
                    )));
                }
            } else {
                return Err(CrabError::InvalidConfiguration(
                    "Block device enabled but no image specified".to_string(),
                ));
            }
        }

        Ok(())
    }
}

impl Default for VmBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MB;

    #[test]
    fn test_builder_default() {
        let builder = VmBuilder::new();
        assert_eq!(builder.config.memory_size, 0);
        assert_eq!(builder.config.vcpu_count, 1);
        assert!(builder.config.name.is_empty());
    }

    #[test]
    fn test_builder_fluent_api() {
        let builder = VmBuilder::new()
            .memory(512 * MB)
            .vcpus(4)
            .name("test-vm")
            .with_console()
            .with_network();

        assert_eq!(builder.config.memory_size, 512 * MB);
        assert_eq!(builder.config.vcpu_count, 4);
        assert_eq!(builder.config.name, "test-vm");
        assert!(builder.config.devices.console_enabled);
        assert!(builder.config.devices.network_enabled);
    }

    #[test]
    fn test_memory_alignment_validation() {
        let result = VmBuilder::new()
            .memory(1000) // Not 16KB aligned
            .vcpus(1)
            .build();

        assert!(result.is_err());
        if let Err(CrabError::InvalidConfiguration(msg)) = result {
            assert!(msg.contains("16KB aligned"));
        }
    }

    #[test]
    fn test_zero_memory_validation() {
        let result = VmBuilder::new().memory(0).build();

        assert!(result.is_err());
    }

    #[test]
    fn test_zero_vcpu_validation() {
        let result = VmBuilder::new()
            .memory(16 * 1024) // 16KB aligned
            .vcpus(0)
            .build();

        assert!(result.is_err());
    }

    #[test]
    fn test_valid_configuration() {
        let result = VmBuilder::new()
            .memory(64 * MB) // 64MB, 16KB aligned
            .vcpus(2)
            .name("valid-vm")
            .build();

        assert!(result.is_ok());
    }
}
