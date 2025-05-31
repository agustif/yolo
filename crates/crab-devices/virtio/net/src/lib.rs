use crab_types::constants::virtio::*;
use crab_types::device::VirtioStatus;
use crab_types::{CrabError, Device, DeviceError, DeviceType, GuestMemory, InterruptRequester};

// VirtIO network device configuration registers (device-specific)
#[repr(C)]
struct VirtioNetConfig {
    /// MAC address
    mac: [u8; 6],
    /// Status word (see VIRTIO_NET_F_* flags)
    status: u16,
    /// Maximum number of virtqueue pairs
    max_virtqueue_pairs: u16,
    /// Maximum Transmission Unit (MTU)
    mtu: u16,
}

pub struct VirtioNet {
    /// VirtIO device status register
    status: VirtioStatus,
    /// Negotiated feature bits
    features: u64,
    /// Device-specific configuration
    config: VirtioNetConfig,
    /// Selected queue index
    queue_sel: u32,
    /// Queue size
    queue_num: u32,
}

impl VirtioNet {
    pub fn new(mac_address: [u8; 6]) -> Self {
        Self {
            status: VirtioStatus::acknowledge(),
            features: 0,
            config: VirtioNetConfig {
                mac: mac_address,
                status: 1, // VIRTIO_NET_S_LINK_UP
                max_virtqueue_pairs: 1,
                mtu: 1500,
            },
            queue_sel: 0,
            queue_num: 0,
        }
    }
}

impl Device for VirtioNet {
    fn device_id(&self) -> u32 {
        VIRTIO_ID_NET
    }

    fn device_type(&self) -> DeviceType {
        DeviceType::VirtioNet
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
            VIRTIO_MMIO_DEVICE_ID => data.copy_from_slice(&VIRTIO_ID_NET.to_le_bytes()),
            VIRTIO_MMIO_VENDOR_ID => data.copy_from_slice(&0x554D4551u32.to_le_bytes()),
            VIRTIO_MMIO_DEVICE_FEATURES => data.copy_from_slice(&self.features.to_le_bytes()),
            VIRTIO_MMIO_QUEUE_NUM_MAX => data.copy_from_slice(&256u32.to_le_bytes()),
            VIRTIO_MMIO_STATUS => data.copy_from_slice(&u32::from(self.status).to_le_bytes()),
            VIRTIO_MMIO_CONFIG_GENERATION => data.copy_from_slice(&1u32.to_le_bytes()),
            0x100 => data.copy_from_slice(&self.config.mac[0..4]),
            0x104 => {
                let mut mac_bytes = [0u8; 4];
                mac_bytes[0..2].copy_from_slice(&self.config.mac[4..6]);
                mac_bytes[2..4].copy_from_slice(&self.config.status.to_le_bytes());
                data.copy_from_slice(&mac_bytes);
            }
            0x108 => data.copy_from_slice(
                &self
                    .config
                    .max_virtqueue_pairs
                    .to_le_bytes()
                    .into_iter()
                    .chain([0u8, 0u8])
                    .collect::<Vec<_>>(),
            ),
            0x10C => data.copy_from_slice(
                &self
                    .config
                    .mtu
                    .to_le_bytes()
                    .into_iter()
                    .chain([0u8, 0u8])
                    .collect::<Vec<_>>(),
            ),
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
        self.status = VirtioStatus::acknowledge();
        self.features = 0;
        self.queue_sel = 0;
        self.queue_num = 0;
        Ok(())
    }

    fn mmio_size(&self) -> u64 {
        0x1000 // 4KB MMIO region
    }
}
