//! Device-related types and enumerations
//!
//! Defines common device types, states, and abstractions used
//! throughout the VMM device subsystem.

use core::fmt;
extern crate alloc;
use crate::errors::DeviceError;
use crate::traits::GuestAddress;

/// Device identifier type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DeviceId(pub u32);

/// Device instance identifier
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DeviceInstanceId(pub u32);

/// Device operational state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceState {
    /// Device is not initialized
    Uninitialized,
    /// Device is initializing
    Initializing,
    /// Device is ready to operate
    Ready,
    /// Device is actively processing requests
    Active,
    /// Device is suspended
    Suspended,
    /// Device has encountered an error
    Error,
    /// Device is being reset
    Resetting,
}

/// Device interrupt configuration
#[derive(Debug, Clone)]
pub struct DeviceInterrupt {
    /// Interrupt vector number
    pub vector: u32,
    /// Interrupt type
    pub interrupt_type: InterruptType,
}

/// Interrupt delivery types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterruptType {
    /// Level-triggered interrupt
    Level,
    /// Edge-triggered interrupt
    Edge,
    /// Message-signaled interrupt
    Msi,
}

/// Device MMIO region descriptor
#[derive(Debug, Clone)]
pub struct MmioRegion {
    /// Base guest physical address
    pub base: GuestAddress,
    /// Size of the region in bytes
    pub size: u64,
    /// Access permissions
    pub permissions: MmioPermissions,
}

/// MMIO access permissions
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MmioPermissions {
    /// Read access allowed
    pub read: bool,
    /// Write access allowed
    pub write: bool,
    /// Execute access allowed (rare for MMIO)
    pub execute: bool,
}

/// Device capability flags
#[derive(Debug, Clone, Copy)]
pub struct DeviceCapabilities {
    /// Device supports hot-plug/unplug
    pub hotplug: bool,
    /// Device supports suspend/resume
    pub suspend_resume: bool,
    /// Device supports migration
    pub migration: bool,
    /// Device supports MSI interrupts
    pub msi: bool,
}

/// Device statistics
#[derive(Debug, Clone, Copy, Default)]
pub struct DeviceStats {
    /// Number of MMIO reads processed
    pub mmio_reads: u64,
    /// Number of MMIO writes processed
    pub mmio_writes: u64,
    /// Number of interrupts generated
    pub interrupts_sent: u64,
    /// Number of errors encountered
    pub errors: u64,
    /// Device uptime in milliseconds
    pub uptime_ms: u64,
}

/// VirtIO device status register values
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VirtioStatus(pub u8);

impl VirtioStatus {
    pub const ACKNOWLEDGE: u8 = 1;
    pub const DRIVER: u8 = 2;
    pub const DRIVER_OK: u8 = 4;
    pub const FEATURES_OK: u8 = 8;
    pub const DEVICE_NEEDS_RESET: u8 = 64;
    pub const FAILED: u8 = 128;

    pub fn new() -> Self {
        Self(0)
    }

    pub fn acknowledge() -> Self {
        Self(Self::ACKNOWLEDGE)
    }

    pub fn set(&mut self, flag: u8) {
        self.0 |= flag;
    }

    pub fn clear(&mut self, flag: u8) {
        self.0 &= !flag;
    }

    pub fn has(&self, flag: u8) -> bool {
        (self.0 & flag) != 0
    }

    pub fn is_driver_ok(&self) -> bool {
        self.has(Self::DRIVER_OK)
    }

    pub fn is_failed(&self) -> bool {
        self.has(Self::FAILED)
    }

    pub fn needs_reset(&self) -> bool {
        self.has(Self::DEVICE_NEEDS_RESET)
    }

    pub fn value(&self) -> u8 {
        self.0
    }
}

impl From<u8> for VirtioStatus {
    fn from(value: u8) -> Self {
        Self(value)
    }
}

impl From<u32> for VirtioStatus {
    fn from(value: u32) -> Self {
        Self(value as u8)
    }
}

impl From<VirtioStatus> for u32 {
    fn from(status: VirtioStatus) -> Self {
        status.0 as u32
    }
}

impl Default for VirtioStatus {
    fn default() -> Self {
        Self::new()
    }
}

/// VirtIO descriptor table entry
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct VirtioDescriptor {
    /// Buffer physical address
    pub addr: u64,
    /// Buffer length
    pub len: u32,
    /// Buffer flags
    pub flags: u16,
    /// Next descriptor index (if VIRTIO_DESC_F_NEXT is set)
    pub next: u16,
}

impl VirtioDescriptor {
    /// Create a new descriptor
    pub fn new(addr: u64, len: u32, flags: u16, next: u16) -> Self {
        Self {
            addr,
            len,
            flags,
            next,
        }
    }

    /// Check if this descriptor has the NEXT flag set
    pub fn has_next(&self) -> bool {
        (self.flags & crate::constants::virtio::VIRTIO_DESC_F_NEXT) != 0
    }

    /// Check if this descriptor is writable
    pub fn is_write(&self) -> bool {
        (self.flags & crate::constants::virtio::VIRTIO_DESC_F_WRITE) != 0
    }

    /// Check if this descriptor points to an indirect table
    pub fn is_indirect(&self) -> bool {
        (self.flags & crate::constants::virtio::VIRTIO_DESC_F_INDIRECT) != 0
    }
}

/// VirtIO queue configuration
#[derive(Debug, Clone)]
pub struct VirtioQueueConfig {
    /// Queue index
    pub index: u16,
    /// Maximum queue size
    pub max_size: u16,
    /// Current queue size
    pub size: u16,
    /// Queue alignment requirement
    pub align: u64,
    /// Descriptor table address
    pub desc_table: Option<GuestAddress>,
    /// Available ring address
    pub avail_ring: Option<GuestAddress>,
    /// Used ring address
    pub used_ring: Option<GuestAddress>,
}

impl Default for DeviceState {
    fn default() -> Self {
        DeviceState::Uninitialized
    }
}

impl Default for MmioPermissions {
    fn default() -> Self {
        Self {
            read: true,
            write: true,
            execute: false,
        }
    }
}

impl Default for DeviceCapabilities {
    fn default() -> Self {
        Self {
            hotplug: false,
            suspend_resume: false,
            migration: false,
            msi: false,
        }
    }
}

impl fmt::Display for DeviceState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DeviceState::Uninitialized => write!(f, "uninitialized"),
            DeviceState::Initializing => write!(f, "initializing"),
            DeviceState::Ready => write!(f, "ready"),
            DeviceState::Active => write!(f, "active"),
            DeviceState::Suspended => write!(f, "suspended"),
            DeviceState::Error => write!(f, "error"),
            DeviceState::Resetting => write!(f, "resetting"),
        }
    }
}

impl fmt::Display for DeviceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl fmt::Display for DeviceInstanceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl DeviceState {
    /// Check if the device can accept requests in this state
    pub fn can_process_requests(&self) -> bool {
        matches!(self, DeviceState::Ready | DeviceState::Active)
    }

    /// Check if the device can be reset from this state
    pub fn can_reset(&self) -> bool {
        !matches!(self, DeviceState::Resetting)
    }

    /// Check if this is an error state
    pub fn is_error(&self) -> bool {
        matches!(self, DeviceState::Error)
    }
}

impl MmioRegion {
    /// Create a new MMIO region
    pub fn new(base: GuestAddress, size: u64) -> Self {
        Self {
            base,
            size,
            permissions: MmioPermissions::default(),
        }
    }

    /// Check if an address falls within this region
    pub fn contains(&self, addr: GuestAddress) -> bool {
        let start = self.base.raw_value();
        let end = start + self.size;
        let addr_val = addr.raw_value();
        addr_val >= start && addr_val < end
    }

    /// Get the offset of an address within this region
    pub fn offset(&self, addr: GuestAddress) -> Option<u64> {
        if self.contains(addr) {
            Some(addr.raw_value() - self.base.raw_value())
        } else {
            None
        }
    }

    /// Get the end address of this region
    pub fn end_addr(&self) -> GuestAddress {
        GuestAddress(self.base.raw_value() + self.size)
    }
}

impl VirtioQueueConfig {
    /// Create a new queue configuration
    pub fn new(index: u16, max_size: u16) -> Self {
        Self {
            index,
            max_size,
            size: 0,
            align: crate::constants::virtio::VIRTIO_QUEUE_ALIGN,
            desc_table: None,
            avail_ring: None,
            used_ring: None,
        }
    }

    /// Check if the queue is properly configured
    pub fn is_configured(&self) -> bool {
        self.size > 0
            && self.desc_table.is_some()
            && self.avail_ring.is_some()
            && self.used_ring.is_some()
    }

    /// Validate queue configuration
    pub fn validate(&self) -> Result<(), DeviceError> {
        if self.size == 0 {
            return Err(DeviceError::ConfigurationError("Queue size is zero".into()));
        }

        if self.size > self.max_size {
            return Err(DeviceError::ConfigurationError(
                "Queue size exceeds maximum".into(),
            ));
        }

        if !self.size.is_power_of_two() {
            return Err(DeviceError::ConfigurationError(
                "Queue size must be power of two".into(),
            ));
        }

        Ok(())
    }
}
