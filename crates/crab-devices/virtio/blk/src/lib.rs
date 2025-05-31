use crab_types::constants::virtio::*;
use crab_types::device::VirtioStatus;
use crab_types::{CrabError, Device, DeviceError, DeviceType, GuestMemory, InterruptRequester};

// VirtIO block device configuration registers (device-specific)
#[repr(C)]
struct VirtioBlkConfig {
    /// Disk capacity in 512-byte sectors
    capacity: u64,
    /// Disk segment size max
    size_max: u32,
    /// Disk segment count max
    seg_max: u32,
    /// Block size
    blk_size: u32,
}

pub struct VirtioBlk {
    /// VirtIO device status register
    status: VirtioStatus,
    /// Negotiated feature bits
    features: u64,
    /// Device-specific configuration
    config: VirtioBlkConfig,
    /// Selected queue index
    queue_sel: u32,
    /// Queue size
    queue_num: u32,
}

impl VirtioBlk {
    pub fn new() -> Self {
        Self {
            status: VirtioStatus::new(),
            features: 0,
            config: VirtioBlkConfig {
                capacity: 1024, // 1024 sectors = 512KB
                size_max: 65536,
                seg_max: 128,
                blk_size: 512,
            },
            queue_sel: 0,
            queue_num: 0,
        }
    }
}

impl Device for VirtioBlk {
    fn device_id(&self) -> u32 {
        VIRTIO_ID_BLK
    }

    fn device_type(&self) -> DeviceType {
        DeviceType::VirtioBlk
    }

    fn mmio_read(&mut self, offset: u64, data: &mut [u8]) -> Result<(), DeviceError> {
        if data.len() != 4 {
            return Err(DeviceError::InvalidMmioAccess {
                offset,
                size: data.len() as u8,
            });
        }

        match offset {
            VIRTIO_MMIO_MAGIC_VALUE => data.copy_from_slice(&VIRTIO_MMIO_MAGIC.to_le_bytes()),
            VIRTIO_MMIO_VERSION_REG => data.copy_from_slice(&VIRTIO_MMIO_VERSION.to_le_bytes()),
            VIRTIO_MMIO_DEVICE_ID => data.copy_from_slice(&VIRTIO_ID_BLK.to_le_bytes()),
            VIRTIO_MMIO_VENDOR_ID => data.copy_from_slice(&0x554D4551u32.to_le_bytes()), // "QEMU" vendor ID
            VIRTIO_MMIO_DEVICE_FEATURES => data.copy_from_slice(&self.features.to_le_bytes()),
            VIRTIO_MMIO_QUEUE_NUM_MAX => data.copy_from_slice(&256u32.to_le_bytes()),
            VIRTIO_MMIO_STATUS => data.copy_from_slice(&u32::from(self.status).to_le_bytes()),
            VIRTIO_MMIO_CONFIG_GENERATION => data.copy_from_slice(&1u32.to_le_bytes()),
            0x100 => data.copy_from_slice(&self.config.capacity.to_le_bytes()[0..4]),
            0x104 => data.copy_from_slice(&self.config.capacity.to_le_bytes()[4..8]),
            0x108 => data.copy_from_slice(&self.config.size_max.to_le_bytes()),
            0x10C => data.copy_from_slice(&self.config.seg_max.to_le_bytes()),
            0x114 => data.copy_from_slice(&self.config.blk_size.to_le_bytes()),
            _ => {
                return Err(DeviceError::InvalidMmioAccess {
                    offset,
                    size: data.len() as u8,
                })
            }
        }
        Ok(())
    }

    fn mmio_write(&mut self, offset: u64, data: &[u8]) -> Result<(), DeviceError> {
        if data.len() != 4 {
            return Err(DeviceError::InvalidMmioAccess {
                offset,
                size: data.len() as u8,
            });
        }

        match offset {
            VIRTIO_MMIO_DEVICE_FEATURES => {
                self.features = u32::from_le_bytes(data.try_into().unwrap()) as u64;
            }
            VIRTIO_MMIO_QUEUE_SEL => {
                self.queue_sel = u32::from_le_bytes(data.try_into().unwrap());
            }
            VIRTIO_MMIO_QUEUE_NUM => {
                self.queue_num = u32::from_le_bytes(data.try_into().unwrap());
            }
            VIRTIO_MMIO_QUEUE_NOTIFY => {
                // Process queue notification - simplified
            }
            VIRTIO_MMIO_STATUS => {
                let status_val = u32::from_le_bytes(data.try_into().unwrap()) as u8;
                self.status = VirtioStatus::from(status_val);
            }
            _ => {
                return Err(DeviceError::InvalidMmioAccess {
                    offset,
                    size: data.len() as u8,
                })
            }
        }
        Ok(())
    }

    fn initialize(&mut self) -> Result<(), DeviceError> {
        self.status = VirtioStatus::new();
        Ok(())
    }

    fn activate(
        &mut self,
        _guest_memory: &dyn GuestMemory,
        _interrupt_requester: &dyn InterruptRequester,
    ) -> Result<(), CrabError> {
        Ok(())
    }

    fn reset(&mut self) -> Result<(), DeviceError> {
        self.status = VirtioStatus::new();
        self.features = 0;
        self.queue_sel = 0;
        self.queue_num = 0;
        Ok(())
    }

    fn mmio_size(&self) -> u64 {
        0x1000 // 4KB MMIO region
    }
}
