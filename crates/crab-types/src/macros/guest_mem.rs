//! Guest memory safety macros
//! 
//! Provides macros for safe guest memory access with automatic bounds
//! checking and proper error handling for out-of-bounds conditions.

/// Get a bounds-checked pointer to guest memory for a specific type
/// 
/// # Safety
/// The returned pointer is only valid for the lifetime of the guest memory
/// and must not outlive the memory region.
/// 
/// # Example
/// ```rust
/// let desc_ptr: *const VirtqDesc = guest_ptr!(guest_mem, addr, VirtqDesc)?;
/// let desc = unsafe { desc_ptr.read() };
/// ```
#[macro_export]
macro_rules! guest_ptr {
    ($guest_mem:expr, $addr:expr, $ty:ty) => {{
        let size = core::mem::size_of::<$ty>();
        let addr_val = $addr.raw_value();
        let guest_size = $guest_mem.size();
        
        if addr_val.checked_add(size as u64).unwrap_or(u64::MAX) > guest_size {
            Err($crate::errors::MemoryError::OutOfBounds {
                addr: addr_val,
                size: size as u64,
                limit: guest_size,
            })
        } else if !$guest_mem.is_valid_range($addr, size as u64) {
            Err($crate::errors::MemoryError::InvalidAddress(addr_val))
        } else {
            unsafe {
                let base_ptr = $guest_mem.as_ptr();
                let offset_ptr = base_ptr.add(addr_val as usize);
                Ok(offset_ptr as *const $ty)
            }
        }
    }};
}

/// Get a mutable bounds-checked pointer to guest memory for a specific type
/// 
/// # Safety
/// The returned pointer is only valid for the lifetime of the guest memory
/// and must not outlive the memory region.
/// 
/// # Example
/// ```rust
/// let desc_ptr: *mut VirtqDesc = guest_ptr_mut!(guest_mem, addr, VirtqDesc)?;
/// unsafe { desc_ptr.write(new_desc) };
/// ```
#[macro_export]
macro_rules! guest_ptr_mut {
    ($guest_mem:expr, $addr:expr, $ty:ty) => {{
        let size = core::mem::size_of::<$ty>();
        let addr_val = $addr.raw_value();
        let guest_size = $guest_mem.size();
        
        if addr_val.checked_add(size as u64).unwrap_or(u64::MAX) > guest_size {
            Err($crate::errors::MemoryError::OutOfBounds {
                addr: addr_val,
                size: size as u64,
                limit: guest_size,
            })
        } else if !$guest_mem.is_valid_range($addr, size as u64) {
            Err($crate::errors::MemoryError::InvalidAddress(addr_val))
        } else {
            unsafe {
                let base_ptr = $guest_mem.as_ptr();
                let offset_ptr = base_ptr.add(addr_val as usize);
                Ok(offset_ptr as *mut $ty)
            }
        }
    }};
}

/// Safely read a typed object from guest memory with bounds checking
/// 
/// # Example
/// ```rust
/// let value: u32 = guest_read!(guest_mem, addr, u32)?;
/// ```
#[macro_export]
macro_rules! guest_read {
    ($guest_mem:expr, $addr:expr, $ty:ty) => {{
        let ptr = $crate::guest_ptr!($guest_mem, $addr, $ty)?;
        unsafe { Ok(ptr.read_unaligned()) }
    }};
}

/// Safely write a typed object to guest memory with bounds checking
/// 
/// # Example
/// ```rust
/// guest_write!(guest_mem, addr, 0x12345678u32)?;
/// ```
#[macro_export]
macro_rules! guest_write {
    ($guest_mem:expr, $addr:expr, $value:expr) => {{
        let ptr = $crate::guest_ptr_mut!($guest_mem, $addr, _)?;
        unsafe { 
            ptr.write_unaligned($value);
            Ok(())
        }
    }};
}

/// Get a bounds-checked slice from guest memory
/// 
/// # Example
/// ```rust
/// let data = guest_slice!(guest_mem, addr, 1024)?;
/// ```
#[macro_export]
macro_rules! guest_slice {
    ($guest_mem:expr, $addr:expr, $len:expr) => {{
        let addr_val = $addr.raw_value();
        let len_val = $len as u64;
        let guest_size = $guest_mem.size();
        
        if addr_val.checked_add(len_val).unwrap_or(u64::MAX) > guest_size {
            Err($crate::errors::MemoryError::OutOfBounds {
                addr: addr_val,
                size: len_val,
                limit: guest_size,
            })
        } else if !$guest_mem.is_valid_range($addr, len_val) {
            Err($crate::errors::MemoryError::InvalidAddress(addr_val))
        } else {
            unsafe {
                let base_ptr = $guest_mem.as_ptr();
                let offset_ptr = base_ptr.add(addr_val as usize);
                Ok(core::slice::from_raw_parts(offset_ptr, $len))
            }
        }
    }};
}

/// Get a mutable bounds-checked slice from guest memory
/// 
/// # Example
/// ```rust
/// let data = guest_slice_mut!(guest_mem, addr, 1024)?;
/// data.fill(0);
/// ```
#[macro_export]
macro_rules! guest_slice_mut {
    ($guest_mem:expr, $addr:expr, $len:expr) => {{
        let addr_val = $addr.raw_value();
        let len_val = $len as u64;
        let guest_size = $guest_mem.size();
        
        if addr_val.checked_add(len_val).unwrap_or(u64::MAX) > guest_size {
            Err($crate::errors::MemoryError::OutOfBounds {
                addr: addr_val,
                size: len_val,
                limit: guest_size,
            })
        } else if !$guest_mem.is_valid_range($addr, len_val) {
            Err($crate::errors::MemoryError::InvalidAddress(addr_val))
        } else {
            unsafe {
                let base_ptr = $guest_mem.as_ptr();
                let offset_ptr = base_ptr.add(addr_val as usize);
                Ok(core::slice::from_raw_parts_mut(offset_ptr, $len))
            }
        }
    }};
}

/// Execute unsafe guest memory operations with safety documentation
/// 
/// # Example
/// ```rust
/// unsafe_guest!("Reading virtqueue descriptor from guest memory", {
///     let ptr = guest_mem.as_ptr().add(offset);
///     ptr.read_unaligned()
/// });
/// ```
#[macro_export]
macro_rules! unsafe_guest {
    ($reason:expr, $block:block) => {{
        // SAFETY: $reason
        unsafe $block
    }};
}

/// Validate guest memory alignment for a specific type
/// 
/// # Example
/// ```rust
/// guest_align_check!(addr, VirtqDesc)?;
/// ```
#[macro_export]
macro_rules! guest_align_check {
    ($addr:expr, $ty:ty) => {{
        let alignment = core::mem::align_of::<$ty>() as u64;
        let addr_val = $addr.raw_value();
        
        if addr_val % alignment != 0 {
            Err($crate::errors::MemoryError::InvalidAlignment {
                addr: addr_val,
                required: alignment,
            })
        } else {
            Ok(())
        }
    }};
}

/// Copy data from guest memory to host buffer with bounds checking
/// 
/// # Example
/// ```rust
/// let mut buffer = [0u8; 512];
/// guest_copy_to_host!(guest_mem, guest_addr, &mut buffer)?;
/// ```
#[macro_export]
macro_rules! guest_copy_to_host {
    ($guest_mem:expr, $guest_addr:expr, $host_buffer:expr) => {{
        let guest_slice = $crate::guest_slice!($guest_mem, $guest_addr, $host_buffer.len())?;
        $host_buffer.copy_from_slice(guest_slice);
        Ok(())
    }};
}

/// Copy data from host buffer to guest memory with bounds checking
/// 
/// # Example
/// ```rust
/// let data = b"Hello, guest!";
/// guest_copy_from_host!(guest_mem, guest_addr, data)?;
/// ```
#[macro_export]
macro_rules! guest_copy_from_host {
    ($guest_mem:expr, $guest_addr:expr, $host_data:expr) => {{
        let guest_slice = $crate::guest_slice_mut!($guest_mem, $guest_addr, $host_data.len())?;
        guest_slice.copy_from_slice($host_data);
        Ok(())
    }};
}

/// Iterate over guest memory regions safely
/// 
/// # Example
/// ```rust
/// guest_foreach!(guest_mem, base_addr, count, VirtqDesc, |i, desc_addr| {
///     let desc: VirtqDesc = guest_read!(guest_mem, desc_addr, VirtqDesc)?;
///     process_descriptor(desc)?;
///     Ok(())
/// });
/// ```
#[macro_export]
macro_rules! guest_foreach {
    ($guest_mem:expr, $base_addr:expr, $count:expr, $ty:ty, |$idx:ident, $addr:ident| $body:expr) => {{
        let item_size = core::mem::size_of::<$ty>() as u64;
        let total_size = item_size.checked_mul($count as u64)
            .ok_or($crate::errors::MemoryError::InvalidAddress($base_addr.raw_value()))?;
        
        // Validate the entire range first
        if !$guest_mem.is_valid_range($base_addr, total_size) {
            return Err($crate::errors::MemoryError::OutOfBounds {
                addr: $base_addr.raw_value(),
                size: total_size,
                limit: $guest_mem.size(),
            }.into());
        }
        
        for $idx in 0..$count {
            let offset = item_size * ($idx as u64);
            let $addr = $crate::traits::GuestAddress($base_addr.raw_value() + offset);
            $body?;
        }
        Ok(())
    }};
}

/// Zero out a region of guest memory safely
/// 
/// # Example
/// ```rust
/// guest_zero!(guest_mem, addr, 4096)?;
/// ```
#[macro_export]
macro_rules! guest_zero {
    ($guest_mem:expr, $addr:expr, $size:expr) => {{
        let slice = $crate::guest_slice_mut!($guest_mem, $addr, $size)?;
        slice.fill(0);
        Ok(())
    }};
}