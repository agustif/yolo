//! VM exit handler macros
//! 
//! Provides macros for cleanly handling VM exits with pattern matching
//! and automatic error handling for unmatched cases.

/// Handle VM exits with pattern matching and automatic error handling
/// 
/// # Example
/// ```rust
/// vm_exit_handler!(exit, {
///     VmExit::MemoryAccess { gpa, is_write, .. } => handle_mmio(gpa, is_write),
///     VmExit::Halt => return Ok(()),
///     VmExit::Interrupt { vector } => inject_interrupt(vector),
/// });
/// ```
#[macro_export]
macro_rules! vm_exit_handler {
    ($exit:expr, { $( $pat:pat => $handler:expr ),+ $(,)? }) => {
        match $exit {
            $( $pat => $handler, )+
            other => {
                log::error!("Unhandled VM exit: {:?}", other);
                Err($crate::errors::HypervisorError::ExecutionFailed(
                    alloc::format!("Unhandled VM exit: {:?}", other)
                ).into())
            }
        }
    };
}

/// Handle VM exits with a default fallback handler
/// 
/// # Example
/// ```rust
/// vm_exit_handler_with_default!(exit, {
///     VmExit::MemoryAccess { gpa, is_write, .. } => handle_mmio(gpa, is_write),
///     VmExit::Halt => return Ok(()),
/// }, |unknown_exit| {
///     log::warn!("Unknown exit, continuing: {:?}", unknown_exit);
///     Ok(())
/// });
/// ```
#[macro_export]
macro_rules! vm_exit_handler_with_default {
    ($exit:expr, { $( $pat:pat => $handler:expr ),+ $(,)? }, $default:expr) => {
        match $exit {
            $( $pat => $handler, )+
            other => $default(other),
        }
    };
}

/// Simplified MMIO handler for common memory access patterns
/// 
/// # Example
/// ```rust
/// mmio_handler!(gpa, is_write, data_size, {
///     VIRTIO_BLK_BASE..=VIRTIO_BLK_END => virtio_blk.handle_mmio(offset, is_write, data_size),
///     VIRTIO_NET_BASE..=VIRTIO_NET_END => virtio_net.handle_mmio(offset, is_write, data_size),
/// });
/// ```
#[macro_export]
macro_rules! mmio_handler {
    ($gpa:expr, $is_write:expr, $data_size:expr, { $( $range:pat => $handler:expr ),+ $(,)? }) => {
        {
            let addr = $gpa.raw_value();
            match addr {
                $( $range => {
                    let base = match stringify!($range).split("..").next() {
                        Some(base_str) => base_str.parse::<u64>().unwrap_or(0),
                        None => 0,
                    };
                    let offset = addr.saturating_sub(base);
                    $handler
                },)+
                _ => {
                    log::warn!("Unhandled MMIO access at {:#x}", addr);
                    Err($crate::errors::DeviceError::InvalidMmioAccess { 
                        offset: addr, 
                        size: $data_size 
                    }.into())
                }
            }
        }
    };
}

/// Generate a VM exit loop with automatic retry logic
/// 
/// # Example
/// ```rust
/// vm_exit_loop!(vcpu, max_exits: 1000, {
///     VmExit::MemoryAccess { gpa, is_write, .. } => handle_mmio(gpa, is_write)?,
///     VmExit::Halt => break,
/// });
/// ```
#[macro_export]
macro_rules! vm_exit_loop {
    ($vcpu:expr, max_exits: $max:expr, { $( $pat:pat => $handler:expr ),+ $(,)? }) => {
        {
            let mut exit_count = 0;
            loop {
                if exit_count >= $max {
                    log::error!("Too many VM exits ({}), aborting", exit_count);
                    break Err($crate::errors::HypervisorError::ExecutionFailed(
                        "VM exit storm detected".into()
                    ).into());
                }
                
                let exit = $vcpu.run()?;
                exit_count += 1;
                
                $crate::vm_exit_handler!(exit, {
                    $( $pat => $handler, )+
                })?;
            }
        }
    };
}