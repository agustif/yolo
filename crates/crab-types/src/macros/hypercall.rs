//! Hypercall handling macros
//! 
//! Provides macros for defining and handling guest-to-host hypercalls
//! with automatic parameter validation and return value handling.

/// Define hypercall constants with automatic name resolution
/// 
/// # Example
/// ```rust
/// hypercall_constants! {
///     SHUTDOWN = 0x1000,
///     CONSOLE_WRITE = 0x1001,
///     GET_TIME = 0x1002,
///     MEMORY_INFO = 0x1003,
/// }
/// ```
#[macro_export]
macro_rules! hypercall_constants {
    ( $( $name:ident = $value:expr ),+ $(,)? ) => {
        $(
            pub const $name: u64 = $value;
        )+
        
        /// Get hypercall name from ID for debugging
        pub fn hypercall_name(call_id: u64) -> &'static str {
            match call_id {
                $( $value => stringify!($name), )+
                _ => "UNKNOWN_HYPERCALL",
            }
        }
        
        /// Check if hypercall ID is valid
        pub fn is_valid_hypercall(call_id: u64) -> bool {
            match call_id {
                $( $value => true, )+
                _ => false,
            }
        }
    };
}

/// Handle hypercall dispatch with pattern matching
/// 
/// # Example
/// ```rust
/// hypercall_dispatch!(vcpu, {
///     SHUTDOWN => handle_shutdown()?,
///     CONSOLE_WRITE => handle_console_write(vcpu)?,
///     GET_TIME => handle_get_time(vcpu)?,
/// });
/// ```
#[macro_export]
macro_rules! hypercall_dispatch {
    ($vcpu:expr, { $( $call_id:ident => $handler:expr ),+ $(,)? }) => {{
        let hypercall_num = $vcpu.get_register($crate::traits::CpuRegister::GeneralPurpose(0))?;
        
        tracing::trace!("Hypercall dispatch: {:#x} ({})", hypercall_num, $crate::hypercall_name(hypercall_num));
        
        match hypercall_num {
            $( $call_id => {
                tracing::debug!("Handling hypercall: {}", stringify!($call_id));
                $handler
            },)+
            _ => {
                tracing::warn!("Unknown hypercall: {:#x}", hypercall_num);
                // Set error return value in register
                $vcpu.set_register($crate::traits::CpuRegister::GeneralPurpose(0), u64::MAX)?;
                Err($crate::errors::HypervisorError::ExecutionFailed(
                    alloc::format!("Unknown hypercall: {:#x}", hypercall_num)
                ).into())
            }
        }
    }};
}

/// Validate hypercall parameters from CPU registers
/// 
/// # Example
/// ```rust
/// hypercall_params!(vcpu, {
///     arg1: GeneralPurpose(1) => u64,
///     buffer_addr: GeneralPurpose(2) => GuestAddress,
///     size: GeneralPurpose(3) => usize, max: 4096,
/// });
/// ```
#[macro_export]
macro_rules! hypercall_params {
    ($vcpu:expr, { $( $name:ident : $reg:expr => $ty:ty $( , $constraint:ident : $limit:expr )? ),+ $(,)? }) => {
        $(
            let $name: $ty = {
                let reg_val = $vcpu.get_register($reg)?;
                let converted = match stringify!($ty) {
                    "u64" => reg_val,
                    "u32" => reg_val as u32 as u64,
                    "usize" => reg_val as usize as u64,
                    "GuestAddress" => reg_val, // Will be wrapped below
                    _ => reg_val,
                };
                
                $( // Optional constraint validation
                    match stringify!($constraint) {
                        "max" => {
                            if converted > $limit {
                                tracing::error!("Hypercall parameter {} exceeds max: {} > {}", 
                                               stringify!($name), converted, $limit);
                                $vcpu.set_register($crate::traits::CpuRegister::GeneralPurpose(0), 1)?; // EINVAL
                                return Ok(());
                            }
                        }
                        "min" => {
                            if converted < $limit {
                                tracing::error!("Hypercall parameter {} below min: {} < {}", 
                                               stringify!($name), converted, $limit);
                                $vcpu.set_register($crate::traits::CpuRegister::GeneralPurpose(0), 1)?; // EINVAL
                                return Ok(());
                            }
                        }
                        _ => compile_error!("Unknown constraint type"),
                    }
                )?
                
                match stringify!($ty) {
                    "GuestAddress" => $crate::traits::GuestAddress(converted) as $ty,
                    "usize" => converted as usize as $ty,
                    "u32" => converted as u32 as $ty,
                    _ => converted as $ty,
                }
            };
        )+
    };
}

/// Handle hypercall with automatic parameter extraction and return value setting
/// 
/// # Example
/// ```rust
/// hypercall_handler!(vcpu, guest_mem, console_write, {
///     params: {
///         buffer_addr: GeneralPurpose(1) => GuestAddress,
///         size: GeneralPurpose(2) => usize, max: 1024,
///     },
///     body: {
///         let data = guest_slice!(guest_mem, buffer_addr, size)?;
///         console.write(data)?;
///         Ok(size as u64) // Return bytes written
///     }
/// });
/// ```
#[macro_export]
macro_rules! hypercall_handler {
    ($vcpu:expr, $guest_mem:expr, $name:ident, {
        params: { $( $param:ident : $reg:expr => $ty:ty $( , $constraint:ident : $limit:expr )? ),* $(,)? },
        body: $body:expr $(,)?
    }) => {{
        tracing::debug!("Executing hypercall: {}", stringify!($name));
        
        // Extract parameters
        $crate::hypercall_params!($vcpu, {
            $( $param: $reg => $ty $( , $constraint: $limit )?, )*
        });
        
        // Execute handler body
        let result: Result<u64, $crate::CrabError> = $body;
        
        // Set return value
        match result {
            Ok(ret_val) => {
                tracing::trace!("Hypercall {} success: {:#x}", stringify!($name), ret_val);
                $vcpu.set_register($crate::traits::CpuRegister::GeneralPurpose(0), ret_val)?;
                Ok(())
            }
            Err(e) => {
                tracing::error!("Hypercall {} failed: {}", stringify!($name), e);
                $vcpu.set_register($crate::traits::CpuRegister::GeneralPurpose(0), u64::MAX)?; // Error
                Err(e)
            }
        }
    }};
}

/// Define a complete hypercall interface with handlers
/// 
/// # Example
/// ```rust
/// hypercall_interface! {
///     VMM_HYPERCALLS {
///         SHUTDOWN = 0x1000 => shutdown_vm,
///         CONSOLE_WRITE = 0x1001 => console_write,
///         GET_TIME = 0x1002 => get_time,
///     }
/// }
/// ```
#[macro_export]
macro_rules! hypercall_interface {
    ( $interface_name:ident { $( $call_name:ident = $call_id:expr => $handler:ident ),+ $(,)? } ) => {
        // Define constants
        $crate::hypercall_constants! {
            $( $call_name = $call_id, )+
        }
        
        // Define dispatcher
        pub fn $interface_name<V, M>(vcpu: &V, guest_mem: &M) -> $crate::CrabResult<()>
        where
            V: $crate::traits::VirtualCpu,
            M: $crate::traits::GuestMemory,
        {
            let hypercall_num = vcpu.get_register($crate::traits::CpuRegister::GeneralPurpose(0))?;
            
            match hypercall_num {
                $( $call_id => $handler(vcpu, guest_mem), )+
                _ => {
                    tracing::warn!("Unknown hypercall in {}: {:#x}", 
                                  stringify!($interface_name), hypercall_num);
                    vcpu.set_register($crate::traits::CpuRegister::GeneralPurpose(0), u64::MAX)?;
                    Ok(())
                }
            }
        }
    };
}

/// Create a hypercall that returns data via guest memory
/// 
/// # Example
/// ```rust
/// hypercall_data_return!(vcpu, guest_mem, {
///     output_addr: GeneralPurpose(1) => GuestAddress,
///     max_size: GeneralPurpose(2) => usize,
/// }, {
///     let data = get_system_info()?;
///     let bytes_to_copy = core::cmp::min(data.len(), max_size);
///     guest_copy_from_host!(guest_mem, output_addr, &data[..bytes_to_copy])?;
///     Ok(bytes_to_copy as u64)
/// });
/// ```
#[macro_export]
macro_rules! hypercall_data_return {
    ($vcpu:expr, $guest_mem:expr, {
        $( $param:ident : $reg:expr => $ty:ty ),+ $(,)?
    }, $body:expr) => {{
        // Extract output parameters
        $crate::hypercall_params!($vcpu, {
            $( $param: $reg => $ty, )+
        });
        
        // Validate output buffer is in guest memory
        $(
            if stringify!($ty) == "GuestAddress" {
                if !$guest_mem.is_valid_range($param, 1) {
                    tracing::error!("Invalid output address: {:#x}", $param.raw_value());
                    $vcpu.set_register($crate::traits::CpuRegister::GeneralPurpose(0), 1)?; // EFAULT
                    return Ok(());
                }
            }
        )+
        
        // Execute body and handle return
        let result: Result<u64, $crate::CrabError> = $body;
        match result {
            Ok(bytes_written) => {
                $vcpu.set_register($crate::traits::CpuRegister::GeneralPurpose(0), bytes_written)?;
                Ok(())
            }
            Err(e) => {
                tracing::error!("Data return hypercall failed: {}", e);
                $vcpu.set_register($crate::traits::CpuRegister::GeneralPurpose(0), u64::MAX)?;
                Err(e)
            }
        }
    }};
}

/// Benchmark hypercall performance
/// 
/// # Example
/// ```rust
/// hypercall_benchmark!("console_write", {
///     console.write(&data)?;
/// });
/// ```
#[macro_export]
macro_rules! hypercall_benchmark {
    ($name:expr, $body:expr) => {{
        #[cfg(feature = "profiling")]
        {
            let start = std::time::Instant::now();
            let result = $body;
            let duration = start.elapsed();
            
            if duration.as_micros() > 100 {
                tracing::warn!("Slow hypercall {}: {:?}", $name, duration);
            } else {
                tracing::trace!("Hypercall {} took {:?}", $name, duration);
            }
            
            result
        }
        #[cfg(not(feature = "profiling"))]
        {
            $body
        }
    }};
}