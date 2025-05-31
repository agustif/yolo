//! VirtIO device macros
//!
//! Provides macros for defining VirtIO devices, handling virtqueues,
//! and managing MMIO operations with reduced boilerplate.

/// Define a VirtIO device with standard boilerplate
///
/// # Example
/// ```rust
/// virtio_device!(Net, VIRTIO_ID_NET, 0x1000, |dev: &mut Net| {
///     dev.setup_queues()?;
///     dev.configure_backend()?;
///     Ok(())
/// });
/// ```
#[macro_export]
macro_rules! virtio_device {
    ($name:ident, $id:expr, $mmio_size:expr, $init:expr) => {
        pub struct $name {
            device_id: u32,
            device_status: $crate::device::VirtioStatus,
            queue_configs: alloc::vec::Vec<$crate::device::VirtioQueueConfig>,
            features: u64,
            mmio_region: Option<$crate::device::MmioRegion>,
            stats: $crate::device::DeviceStats,
        }

        impl $name {
            pub fn new() -> Self {
                Self {
                    device_id: $id,
                    device_status: $crate::device::VirtioStatus::new(),
                    queue_configs: alloc::vec::Vec::new(),
                    features: 0,
                    mmio_region: None,
                    stats: $crate::device::DeviceStats::default(),
                }
            }
        }

        impl $crate::traits::Device for $name {
            fn device_id(&self) -> u32 {
                self.device_id
            }

            fn device_type(&self) -> $crate::traits::DeviceType {
                match $id {
                    $crate::constants::virtio::VIRTIO_ID_NET => {
                        $crate::traits::DeviceType::VirtioNet
                    }
                    $crate::constants::virtio::VIRTIO_ID_BLK => {
                        $crate::traits::DeviceType::VirtioBlk
                    }
                    $crate::constants::virtio::VIRTIO_ID_RNG => {
                        $crate::traits::DeviceType::VirtioRng
                    }
                    $crate::constants::virtio::VIRTIO_ID_CONSOLE => {
                        $crate::traits::DeviceType::VirtioConsole
                    }
                    _ => $crate::traits::DeviceType::Unknown($id),
                }
            }

            fn mmio_read(
                &mut self,
                offset: u64,
                data: &mut [u8],
            ) -> Result<(), $crate::errors::DeviceError> {
                self.stats.mmio_reads += 1;
                self.handle_mmio_read(offset, data)
            }

            fn mmio_write(
                &mut self,
                offset: u64,
                data: &[u8],
            ) -> Result<(), $crate::errors::DeviceError> {
                self.stats.mmio_writes += 1;
                self.handle_mmio_write(offset, data)
            }

            fn initialize(&mut self) -> Result<(), $crate::errors::DeviceError> {
                let init_fn: fn(&mut Self) -> Result<(), $crate::errors::DeviceError> = $init;
                init_fn(self)
            }

            fn reset(&mut self) -> Result<(), $crate::errors::DeviceError> {
                self.device_status = $crate::device::VirtioStatus::new();
                self.queue_configs.clear();
                self.features = 0;
                Ok(())
            }

            fn mmio_size(&self) -> u64 {
                $mmio_size
            }
        }
    };
}

/// Handle VirtIO MMIO register access with standard register layout
///
/// # Example
/// ```rust
/// virtio_mmio_registers!(offset, data, is_write, {
///     MAGIC => self.magic_value,
///     VERSION => self.version,
///     DEVICE_ID => self.device_id,
///     STATUS => self.device_status.0,
/// });
/// ```
#[macro_export]
macro_rules! virtio_mmio_registers {
    ($offset:expr, $data:expr, $is_write:expr, { $( $reg:ident => $field:expr ),+ $(,)? }) => {
        match $offset {
            $(
                $crate::virtio_mmio_offset!($reg) => {
                    if $is_write {
                        if $data.len() >= 4 {
                            let value = u32::from_le_bytes([
                                $data[0], $data[1], $data[2], $data[3]
                            ]);
                            $field = value;
                        }
                    } else {
                        if $data.len() >= 4 {
                            let bytes = ($field as u32).to_le_bytes();
                            $data[..4].copy_from_slice(&bytes);
                        }
                    }
                }
            )+
            _ => return Err($crate::errors::DeviceError::InvalidMmioAccess {
                offset: $offset,
                size: $data.len() as u8,
            }),
        }
    };
}

/// Generate VirtIO MMIO register offsets
#[macro_export]
macro_rules! virtio_mmio_offset {
    (MAGIC) => {
        0x000
    };
    (VERSION) => {
        0x004
    };
    (DEVICE_ID) => {
        0x008
    };
    (VENDOR_ID) => {
        0x00c
    };
    (DEVICE_FEATURES) => {
        0x010
    };
    (DEVICE_FEATURES_SEL) => {
        0x014
    };
    (DRIVER_FEATURES) => {
        0x020
    };
    (DRIVER_FEATURES_SEL) => {
        0x024
    };
    (QUEUE_SEL) => {
        0x030
    };
    (QUEUE_NUM_MAX) => {
        0x034
    };
    (QUEUE_NUM) => {
        0x038
    };
    (QUEUE_READY) => {
        0x044
    };
    (QUEUE_NOTIFY) => {
        0x050
    };
    (INTERRUPT_STATUS) => {
        0x060
    };
    (INTERRUPT_ACK) => {
        0x064
    };
    (STATUS) => {
        0x070
    };
    (QUEUE_DESC_LOW) => {
        0x080
    };
    (QUEUE_DESC_HIGH) => {
        0x084
    };
    (QUEUE_AVAIL_LOW) => {
        0x090
    };
    (QUEUE_AVAIL_HIGH) => {
        0x094
    };
    (QUEUE_USED_LOW) => {
        0x0a0
    };
    (QUEUE_USED_HIGH) => {
        0x0a4
    };
    (CONFIG_GENERATION) => {
        0x0fc
    };
    (CONFIG) => {
        0x100
    };
}

/// Handle virtqueue operations with pattern matching
///
/// # Example
/// ```rust
/// virtqueue_match!(queue_idx, descriptor, {
///     READ_REQUEST => self.handle_read(descriptor)?,
///     WRITE_REQUEST => self.handle_write(descriptor)?,
///     FLUSH_REQUEST => self.handle_flush()?,
/// });
/// ```
#[macro_export]
macro_rules! virtqueue_match {
    ($queue_idx:expr, $desc:expr, { $( $pattern:pat => $handler:expr ),+ $(,)? }) => {
        {
            let request_type = $desc.flags; // Simplified - real implementation would parse descriptor
            match request_type {
                $( $pattern => $handler, )+
                _ => {
                    log::warn!("Unknown virtqueue request type: {}", request_type);
                    Err($crate::errors::DeviceError::ConfigurationError(
                        "Unknown request type".into()
                    ))
                }
            }
        }
    };
}

/// Setup VirtIO device with standard queues and features
///
/// # Example
/// ```rust
/// virtio_setup!(device, {
///     queues: [("rx", 256), ("tx", 256)],
///     features: VIRTIO_NET_F_MAC | VIRTIO_NET_F_STATUS,
///     config_space: 64,
/// });
/// ```
#[macro_export]
macro_rules! virtio_setup {
    ($device:expr, {
        queues: [ $( ($name:expr, $size:expr) ),+ $(,)? ],
        features: $features:expr,
        config_space: $config_size:expr $(,)?
    }) => {
        {
            let mut queue_idx = 0;
            $(
                let queue_config = $crate::device::VirtioQueueConfig::new(queue_idx, $size);
                $device.queue_configs.push(queue_config);
                log::debug!("Added {} queue with size {}", $name, $size);
                queue_idx += 1;
            )+

            $device.features = $features;
            log::info!("VirtIO device initialized with {} queues, features: {:#x}",
                      queue_idx, $features);

            Ok(())
        }
    };
}

/// Generate VirtIO interrupt injection with rate limiting
///
/// # Example
/// ```rust
/// virtio_interrupt!(device, vector: 32, rate_limit: 1000);
/// ```
#[macro_export]
macro_rules! virtio_interrupt {
    ($device:expr, vector: $vector:expr, rate_limit: $limit:expr) => {{
        use core::sync::atomic::{AtomicU64, Ordering};
        static LAST_INTERRUPT_TIME: AtomicU64 = AtomicU64::new(0);
        static INTERRUPT_COUNT: AtomicU64 = AtomicU64::new(0);

        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;

        let last_time = LAST_INTERRUPT_TIME.load(Ordering::Relaxed);
        let count = INTERRUPT_COUNT.fetch_add(1, Ordering::Relaxed);

        // Rate limiting: max $limit interrupts per second
        if now.saturating_sub(last_time) < 1000 && count % $limit != 0 {
            return Ok(()); // Skip this interrupt
        }

        LAST_INTERRUPT_TIME.store(now, Ordering::Relaxed);
        $device.stats.interrupts_sent += 1;

        log::trace!("VirtIO interrupt {} injected", $vector);
        // Actual interrupt injection would happen here via hypervisor
        Ok(())
    }};
}

/// Validate VirtIO queue configuration
///
/// # Example
/// ```rust
/// virtio_queue_validate!(queue_config, {
///     max_size: 1024,
///     min_size: 16,
///     required_alignment: 4096,
/// });
/// ```
#[macro_export]
macro_rules! virtio_queue_validate {
    ($queue:expr, {
        max_size: $max:expr,
        min_size: $min:expr,
        required_alignment: $align:expr $(,)?
    }) => {{
        if $queue.size > $max {
            return Err($crate::errors::DeviceError::ConfigurationError(
                alloc::format!("Queue size {} exceeds maximum {}", $queue.size, $max),
            ));
        }

        if $queue.size < $min {
            return Err($crate::errors::DeviceError::ConfigurationError(
                alloc::format!("Queue size {} below minimum {}", $queue.size, $min),
            ));
        }

        if !$queue.size.is_power_of_two() {
            return Err($crate::errors::DeviceError::ConfigurationError(
                "Queue size must be power of two".into(),
            ));
        }

        if let Some(desc_addr) = $queue.desc_table {
            if desc_addr.raw_value() % $align != 0 {
                return Err($crate::errors::DeviceError::ConfigurationError(
                    alloc::format!("Queue descriptor table not aligned to {}", $align),
                ));
            }
        }

        Ok(())
    }};
}
