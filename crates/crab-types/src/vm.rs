//! VM configuration and specification types
//!
//! Defines the structures used to configure and specify VM parameters,
//! device configurations, and boot settings.

use core::fmt;
extern crate alloc;
use crate::constants::cpu::*;
use crate::constants::memory::*;
use crate::errors::ConfigurationError;
use alloc::{string::String, vec::Vec};

/// Complete VM specification
#[derive(Debug, Clone)]
pub struct VmSpec {
    /// VM configuration
    pub config: VmConfig,
    /// Boot configuration
    pub boot: BootConfig,
    /// Device specifications
    pub devices: Vec<DeviceSpec>,
}

/// Core VM configuration parameters
#[derive(Debug, Clone)]
pub struct VmConfig {
    /// Memory size in bytes
    pub memory_size: u64,
    /// Number of vCPUs
    pub vcpu_count: u32,
    /// VM name/identifier
    pub name: String,
}

/// Boot configuration parameters
#[derive(Debug, Clone)]
pub struct BootConfig {
    /// Kernel image path or data
    pub kernel: KernelSpec,
    /// Optional initrd configuration
    pub initrd: Option<InitrdSpec>,
    /// Kernel command line arguments
    pub cmdline: String,
}

/// Kernel specification
#[derive(Debug, Clone)]
pub struct KernelSpec {
    /// Kernel file path
    pub path: String,
    /// Kernel format
    pub format: KernelFormat,
    /// Load address override (optional)
    pub load_addr: Option<u64>,
}

/// Initrd specification
#[derive(Debug, Clone)]
pub struct InitrdSpec {
    /// Initrd file path
    pub path: String,
    /// Load address (optional, auto-calculated if None)
    pub load_addr: Option<u64>,
}

/// Supported kernel formats
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KernelFormat {
    /// Uncompressed ELF kernel (x86_64 PVH)
    Elf,
    /// ARM64 Image format
    Image,
    /// Raw binary
    Raw,
}

/// Device specification
#[derive(Debug, Clone)]
pub enum DeviceSpec {
    /// VirtIO block device
    VirtioBlk {
        /// Disk image file path
        path: String,
        /// Read-only flag
        readonly: bool,
        /// Direct I/O flag
        direct: bool,
    },
    /// VirtIO network device
    VirtioNet {
        /// MAC address (auto-generated if None)
        mac: Option<[u8; 6]>,
        /// Backend type
        backend: NetBackend,
    },
    /// VirtIO RNG device
    VirtioRng {
        /// Entropy source
        source: RngSource,
    },
    /// VirtIO console device
    VirtioConsole {
        /// Console output destination
        output: ConsoleOutput,
    },
    /// UART device
    Uart {
        /// UART type
        uart_type: UartType,
        /// Output destination
        output: ConsoleOutput,
    },
}

/// Network backend types
#[derive(Debug, Clone)]
pub enum NetBackend {
    /// macOS vmnet framework (NAT mode)
    VmnetNat,
    /// macOS vmnet framework (bridged mode)
    VmnetBridged { interface: String },
    /// User-mode networking (SLIRP-like)
    UserMode,
}

/// RNG entropy sources
#[derive(Debug, Clone)]
pub enum RngSource {
    /// Host /dev/urandom
    HostRandom,
    /// Hardware RNG if available
    Hardware,
    /// Deterministic for testing
    Deterministic { seed: u64 },
}

/// Console output destinations
#[derive(Debug, Clone)]
pub enum ConsoleOutput {
    /// Standard output/input
    Stdio,
    /// File path
    File { path: String },
    /// TCP socket
    Socket { addr: String, port: u16 },
    /// No output (null)
    Null,
}

/// UART device types
#[derive(Debug, Clone, Copy)]
pub enum UartType {
    /// 16550A UART (x86)
    Uart16550,
    /// PL011 UART (ARM)
    Pl011,
}

/// Resource limits for the VM
#[derive(Debug, Clone)]
pub struct ResourceLimits {
    /// Maximum memory usage
    pub max_memory: u64,
    /// Maximum CPU usage percentage
    pub max_cpu_percent: u8,
    /// Maximum disk I/O bandwidth (bytes/sec)
    pub max_disk_bw: Option<u64>,
    /// Maximum network bandwidth (bytes/sec)
    pub max_net_bw: Option<u64>,
}

impl Default for VmConfig {
    fn default() -> Self {
        Self {
            memory_size: DEFAULT_VM_MEMORY_SIZE,
            vcpu_count: DEFAULT_VCPU_COUNT,
            name: String::from("crab-vm"),
        }
    }
}

impl Default for BootConfig {
    fn default() -> Self {
        Self {
            kernel: KernelSpec {
                path: String::new(),
                format: KernelFormat::Elf,
                load_addr: None,
            },
            initrd: None,
            cmdline: String::from("console=ttyS0 reboot=k panic=1"),
        }
    }
}

impl VmConfig {
    /// Create a new VM configuration with validation
    pub fn new(
        memory_size: u64,
        vcpu_count: u32,
        name: String,
    ) -> Result<Self, ConfigurationError> {
        // Validate memory size
        if memory_size < MIN_VM_MEMORY_SIZE {
            return Err(ConfigurationError::InvalidMemorySize(memory_size));
        }
        if memory_size > MAX_VM_MEMORY_SIZE {
            return Err(ConfigurationError::InvalidMemorySize(memory_size));
        }

        // Validate vCPU count
        if vcpu_count == 0 || vcpu_count > MAX_VCPU_COUNT {
            return Err(ConfigurationError::InvalidCpuCount(vcpu_count));
        }

        // Validate name
        if name.is_empty() {
            return Err(ConfigurationError::MissingField("name".into()));
        }

        Ok(Self {
            memory_size,
            vcpu_count,
            name,
        })
    }

    /// Validate the configuration
    pub fn validate(&self) -> Result<(), ConfigurationError> {
        if self.memory_size < MIN_VM_MEMORY_SIZE || self.memory_size > MAX_VM_MEMORY_SIZE {
            return Err(ConfigurationError::InvalidMemorySize(self.memory_size));
        }

        if self.vcpu_count == 0 || self.vcpu_count > MAX_VCPU_COUNT {
            return Err(ConfigurationError::InvalidCpuCount(self.vcpu_count));
        }

        if self.name.is_empty() {
            return Err(ConfigurationError::MissingField("name".into()));
        }

        Ok(())
    }

    /// Check if memory size is aligned properly
    pub fn is_memory_aligned(&self) -> bool {
        self.memory_size % PAGE_SIZE == 0
    }

    /// Align memory size to page boundary
    pub fn align_memory(&mut self) {
        let remainder = self.memory_size % PAGE_SIZE;
        if remainder != 0 {
            self.memory_size += PAGE_SIZE - remainder;
        }
    }
}

impl BootConfig {
    /// Validate boot configuration
    pub fn validate(&self) -> Result<(), ConfigurationError> {
        if self.kernel.path.is_empty() {
            return Err(ConfigurationError::MissingField("kernel.path".into()));
        }

        if self.cmdline.len() > crate::constants::boot::MAX_CMDLINE_LENGTH {
            return Err(ConfigurationError::InvalidDeviceSpec(
                "Command line too long".into(),
            ));
        }

        Ok(())
    }
}

impl VmSpec {
    /// Create a new VM specification
    pub fn new(config: VmConfig, boot: BootConfig) -> Self {
        Self {
            config,
            boot,
            devices: Vec::new(),
        }
    }

    /// Add a device to the specification
    pub fn add_device(&mut self, device: DeviceSpec) {
        self.devices.push(device);
    }

    /// Validate the entire specification
    pub fn validate(&self) -> Result<(), ConfigurationError> {
        self.config.validate()?;
        self.boot.validate()?;

        // Validate devices
        for device in &self.devices {
            device.validate()?;
        }

        Ok(())
    }

    /// Get the total number of devices
    pub fn device_count(&self) -> usize {
        self.devices.len()
    }

    /// Find devices by type
    pub fn devices_of_type(&self, device_type: &str) -> Vec<&DeviceSpec> {
        self.devices
            .iter()
            .filter(|d| d.device_type() == device_type)
            .collect()
    }
}

impl DeviceSpec {
    /// Get the device type as a string
    pub fn device_type(&self) -> &'static str {
        match self {
            DeviceSpec::VirtioBlk { .. } => "virtio-blk",
            DeviceSpec::VirtioNet { .. } => "virtio-net",
            DeviceSpec::VirtioRng { .. } => "virtio-rng",
            DeviceSpec::VirtioConsole { .. } => "virtio-console",
            DeviceSpec::Uart { .. } => "uart",
        }
    }

    /// Validate device specification
    pub fn validate(&self) -> Result<(), ConfigurationError> {
        match self {
            DeviceSpec::VirtioBlk { path, .. } => {
                if path.is_empty() {
                    return Err(ConfigurationError::MissingField("disk.path".into()));
                }
            }
            DeviceSpec::VirtioNet { .. } => {
                // Network devices are always valid for now
            }
            DeviceSpec::VirtioRng { .. } => {
                // RNG devices are always valid
            }
            DeviceSpec::VirtioConsole { .. } => {
                // Console devices are always valid
            }
            DeviceSpec::Uart { .. } => {
                // UART devices are always valid
            }
        }
        Ok(())
    }
}

impl fmt::Display for KernelFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KernelFormat::Elf => write!(f, "ELF"),
            KernelFormat::Image => write!(f, "Image"),
            KernelFormat::Raw => write!(f, "Raw"),
        }
    }
}

impl fmt::Display for DeviceSpec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DeviceSpec::VirtioBlk { path, readonly, .. } => {
                write!(
                    f,
                    "virtio-blk({}{})",
                    path,
                    if *readonly { ",ro" } else { "" }
                )
            }
            DeviceSpec::VirtioNet { mac, backend } => {
                let mac_str = mac
                    .map(|m| {
                        alloc::format!(
                            "{:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}",
                            m[0],
                            m[1],
                            m[2],
                            m[3],
                            m[4],
                            m[5]
                        )
                    })
                    .unwrap_or_else(|| "auto".into());
                write!(f, "virtio-net(mac={},backend={:?})", mac_str, backend)
            }
            DeviceSpec::VirtioRng { source } => {
                write!(f, "virtio-rng(source={:?})", source)
            }
            DeviceSpec::VirtioConsole { output } => {
                write!(f, "virtio-console(output={:?})", output)
            }
            DeviceSpec::Uart { uart_type, output } => {
                write!(f, "uart(type={:?},output={:?})", uart_type, output)
            }
        }
    }
}
