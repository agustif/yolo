//! VM configuration types and default settings
//!
//! Defines the configuration structures used to specify VM parameters,
//! boot settings, and device configurations.

use std::path::PathBuf;

/// Complete VM configuration
#[derive(Debug, Clone)]
pub struct VmConfig {
    /// Basic VM settings
    pub memory_size: u64,
    pub vcpu_count: u32,
    pub name: String,
    
    /// Boot configuration
    pub boot: BootConfig,
    
    /// Device configuration
    pub devices: DeviceConfig,
}

/// Boot configuration for kernel and OS setup
#[derive(Debug, Clone)]
pub struct BootConfig {
    /// Path to kernel image (vmlinux, bzImage, etc.)
    pub kernel_path: Option<PathBuf>,
    
    /// Path to initrd/initramfs image
    pub initrd_path: Option<PathBuf>,
    
    /// Path to root filesystem image
    pub rootfs_path: Option<PathBuf>,
    
    /// Kernel command line arguments
    pub cmdline: String,
    
    /// Boot protocol (direct, BIOS, UEFI)
    pub boot_protocol: BootProtocol,
    
    /// Kernel entry point (for direct boot)
    pub entry_point: Option<u64>,
}

/// Device configuration for VM peripherals
#[derive(Debug, Clone)]
pub struct DeviceConfig {
    /// Enable console device for I/O
    pub console_enabled: bool,
    
    /// Capture console output
    pub console_capture: bool,
    
    /// Enable virtio-net networking
    pub network_enabled: bool,
    
    /// Enable virtio-blk block device
    pub block_enabled: bool,
    
    /// Block device image path
    pub block_image: Option<PathBuf>,
    
    /// Enable virtio-rng random device
    pub rng_enabled: bool,
    
    /// Enable 9p filesystem sharing
    pub fs_enabled: bool,
    
    /// 9p shared directory path
    pub fs_share_path: Option<PathBuf>,
}

/// Boot protocol options
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BootProtocol {
    /// Direct kernel boot (PVH-like)
    Direct,
    /// Legacy BIOS boot
    Bios,
    /// UEFI boot
    Uefi,
}

impl Default for VmConfig {
    fn default() -> Self {
        Self {
            memory_size: 0,
            vcpu_count: 1,
            name: String::new(),
            boot: BootConfig::default(),
            devices: DeviceConfig::default(),
        }
    }
}

impl Default for BootConfig {
    fn default() -> Self {
        Self {
            kernel_path: None,
            initrd_path: None,
            rootfs_path: None,
            cmdline: "console=ttyS0 quiet".to_string(),
            boot_protocol: BootProtocol::Direct,
            entry_point: None,
        }
    }
}

impl Default for DeviceConfig {
    fn default() -> Self {
        Self {
            console_enabled: true,
            console_capture: true,
            network_enabled: false,
            block_enabled: false,
            block_image: None,
            rng_enabled: false,
            fs_enabled: false,
            fs_share_path: None,
        }
    }
}

impl VmConfig {
    /// Create a minimal VM configuration
    pub fn minimal(memory_size: u64) -> Self {
        Self {
            memory_size,
            vcpu_count: 1,
            name: "minimal-vm".to_string(),
            boot: BootConfig::default(),
            devices: DeviceConfig {
                console_enabled: true,
                console_capture: true,
                ..DeviceConfig::default()
            },
        }
    }
    
    /// Create a development VM configuration
    pub fn development(memory_size: u64) -> Self {
        Self {
            memory_size,
            vcpu_count: 2,
            name: "dev-vm".to_string(),
            boot: BootConfig::default(),
            devices: DeviceConfig {
                console_enabled: true,
                console_capture: true,
                network_enabled: true,
                rng_enabled: true,
                ..DeviceConfig::default()
            },
        }
    }
    
    /// Create a Python execution VM configuration
    pub fn python_executor(memory_size: u64) -> Self {
        Self {
            memory_size,
            vcpu_count: 1,
            name: "python-vm".to_string(),
            boot: BootConfig {
                cmdline: "console=ttyS0 quiet init=/sbin/init".to_string(),
                ..BootConfig::default()
            },
            devices: DeviceConfig {
                console_enabled: true,
                console_capture: true,
                rng_enabled: true,
                ..DeviceConfig::default()
            },
        }
    }
    
    /// Validate configuration parameters
    pub fn validate(&self) -> Result<(), String> {
        if self.memory_size == 0 {
            return Err("Memory size cannot be zero".to_string());
        }
        
        if self.memory_size % 16384 != 0 {
            return Err("Memory size must be 16KB aligned".to_string());
        }
        
        if self.vcpu_count == 0 {
            return Err("vCPU count cannot be zero".to_string());
        }
        
        if self.vcpu_count > 64 {
            return Err("vCPU count cannot exceed 64".to_string());
        }
        
        if self.devices.block_enabled && self.devices.block_image.is_none() {
            return Err("Block device enabled but no image specified".to_string());
        }
        
        if self.devices.fs_enabled && self.devices.fs_share_path.is_none() {
            return Err("Filesystem sharing enabled but no path specified".to_string());
        }
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MB;

    #[test]
    fn test_default_config() {
        let config = VmConfig::default();
        assert_eq!(config.memory_size, 0);
        assert_eq!(config.vcpu_count, 1);
        assert!(config.name.is_empty());
        assert!(config.devices.console_enabled);
        assert!(!config.devices.network_enabled);
    }

    #[test]
    fn test_minimal_config() {
        let config = VmConfig::minimal(64 * MB);
        assert_eq!(config.memory_size, 64 * MB);
        assert_eq!(config.vcpu_count, 1);
        assert_eq!(config.name, "minimal-vm");
        assert!(config.devices.console_enabled);
        assert!(!config.devices.network_enabled);
    }

    #[test]
    fn test_development_config() {
        let config = VmConfig::development(512 * MB);
        assert_eq!(config.memory_size, 512 * MB);
        assert_eq!(config.vcpu_count, 2);
        assert!(config.devices.network_enabled);
        assert!(config.devices.rng_enabled);
    }

    #[test]
    fn test_python_executor_config() {
        let config = VmConfig::python_executor(256 * MB);
        assert_eq!(config.name, "python-vm");
        assert!(config.boot.cmdline.contains("init=/sbin/init"));
        assert!(config.devices.console_capture);
    }

    #[test]
    fn test_config_validation() {
        let mut config = VmConfig::minimal(64 * MB);
        assert!(config.validate().is_ok());

        config.memory_size = 0;
        assert!(config.validate().is_err());

        config.memory_size = 1000; // Not 16KB aligned
        assert!(config.validate().is_err());

        config.memory_size = 64 * MB;
        config.vcpu_count = 0;
        assert!(config.validate().is_err());

        config.vcpu_count = 100; // Too many
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_boot_protocol() {
        let config = VmConfig::default();
        assert_eq!(config.boot.boot_protocol, BootProtocol::Direct);
        
        match config.boot.boot_protocol {
            BootProtocol::Direct => (),
            _ => panic!("Expected Direct boot protocol"),
        }
    }
}