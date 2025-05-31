//! Profiling and hypercall macros
//! 
//! Provides macros for performance profiling, tracing, and hypercall
//! handling with minimal overhead in production builds.

/// Create a profiling span for performance measurement
/// 
/// # Example
/// ```rust
/// profile_span!("vm_exit_handler", {
///     handle_mmio_access(gpa, is_write)?;
/// });
/// ```
#[macro_export]
macro_rules! profile_span {
    ($name:expr, $block:block) => {{
        #[cfg(feature = "profiling")]
        {
            let _span = tracing::info_span!($name).entered();
            $block
        }
        #[cfg(not(feature = "profiling"))]
        {
            $block
        }
    }};
}

/// Profile a function call with automatic timing
/// 
/// # Example
/// ```rust
/// let result = profile_call!("load_kernel", load_kernel(&guest_mem, &kernel_data))?;
/// ```
#[macro_export]
macro_rules! profile_call {
    ($name:expr, $call:expr) => {{
        #[cfg(feature = "profiling")]
        {
            let start = std::time::Instant::now();
            let result = $call;
            let duration = start.elapsed();
            tracing::info!("{} took {:?}", $name, duration);
            result
        }
        #[cfg(not(feature = "profiling"))]
        {
            $call
        }
    }};
}

/// Measure and log performance metrics with counters
/// 
/// # Example
/// ```rust
/// perf_counter!("vm_exits", 1);
/// perf_counter!("mmio_reads", data.len());
/// ```
#[macro_export]
macro_rules! perf_counter {
    ($name:expr, $value:expr) => {{
        #[cfg(feature = "profiling")]
        {
            use core::sync::atomic::{AtomicU64, Ordering};
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            let new_value = COUNTER.fetch_add($value, Ordering::Relaxed) + $value;
            if new_value % 1000 == 0 {
                tracing::debug!("{}: {}", $name, new_value);
            }
        }
    }};
}

/// Create a timed scope that logs duration on drop
/// 
/// # Example
/// ```rust
/// {
///     let _timer = timed_scope!("device_initialization");
///     device.initialize()?;
/// } // Automatically logs duration
/// ```
#[macro_export]
macro_rules! timed_scope {
    ($name:expr) => {{
        #[cfg(feature = "profiling")]
        {
            struct Timer {
                name: &'static str,
                start: std::time::Instant,
            }
            
            impl Drop for Timer {
                fn drop(&mut self) {
                    let duration = self.start.elapsed();
                    tracing::debug!("{} completed in {:?}", self.name, duration);
                }
            }
            
            Timer {
                name: $name,
                start: std::time::Instant::now(),
            }
        }
        #[cfg(not(feature = "profiling"))]
        {
            ()
        }
    }};
}

/// Handle hypercalls with pattern matching and validation
/// 
/// # Example
/// ```rust
/// hypercall!(vcpu, {
///     HYPERCALL_SHUTDOWN => handle_shutdown()?,
///     HYPERCALL_PUTCHAR => handle_putchar(vcpu.get_register(CpuRegister::GeneralPurpose(0))?)?,
///     HYPERCALL_GET_TIME => handle_get_time(vcpu)?,
/// });
/// ```
#[macro_export]
macro_rules! hypercall {
    ($vcpu:expr, { $( $call_id:expr => $handler:expr ),+ $(,)? }) => {{
        // Get hypercall number from appropriate register
        let hypercall_num = $vcpu.get_register($crate::traits::CpuRegister::GeneralPurpose(0))?;
        
        match hypercall_num {
            $( $call_id => {
                tracing::trace!("Handling hypercall {:#x}", $call_id);
                $handler
            },)+
            _ => {
                tracing::warn!("Unknown hypercall: {:#x}", hypercall_num);
                Err($crate::errors::HypervisorError::ExecutionFailed(
                    alloc::format!("Unknown hypercall: {:#x}", hypercall_num)
                ).into())
            }
        }
    }};
}

/// Define hypercall constants and handlers
/// 
/// # Example
/// ```rust
/// hypercall_define!(
///     SHUTDOWN = 0x1000,
///     PUTCHAR = 0x1001,
///     GET_TIME = 0x1002,
/// );
/// ```
#[macro_export]
macro_rules! hypercall_define {
    ( $( $name:ident = $value:expr ),+ $(,)? ) => {
        $(
            pub const $name: u64 = $value;
        )+
        
        pub fn hypercall_name(call_id: u64) -> &'static str {
            match call_id {
                $( $value => stringify!($name), )+
                _ => "UNKNOWN",
            }
        }
    };
}

/// Log hypercall entry and exit with parameters
/// 
/// # Example
/// ```rust
/// hypercall_trace!(HYPERCALL_PUTCHAR, "char={}", char_value, {
///     console.putchar(char_value)?;
///     Ok(0) // Return value
/// });
/// ```
#[macro_export]
macro_rules! hypercall_trace {
    ($call_id:expr, $fmt:expr, $( $arg:expr ),*, $block:block) => {{
        tracing::debug!("Hypercall {} entry: {}", 
                       $crate::hypercall_name($call_id), 
                       format!($fmt, $( $arg ),*));
        
        let result = $block;
        
        match &result {
            Ok(ret_val) => tracing::debug!("Hypercall {} exit: success, return={:#x}", 
                                         $crate::hypercall_name($call_id), ret_val),
            Err(e) => tracing::debug!("Hypercall {} exit: error: {}", 
                                    $crate::hypercall_name($call_id), e),
        }
        
        result
    }};
}

/// Validate hypercall parameters with bounds checking
/// 
/// # Example
/// ```rust
/// hypercall_validate!(
///     addr: guest_addr, range: 0..guest_mem.size(),
///     size: buffer_size, max: 4096,
/// );
/// ```
#[macro_export]
macro_rules! hypercall_validate {
    ( $( $param:ident : $value:expr, $check:ident : $constraint:expr ),+ $(,)? ) => {
        $(
            match stringify!($check) {
                "range" => {
                    if !$constraint.contains(&$value) {
                        return Err($crate::errors::HypervisorError::ExecutionFailed(
                            alloc::format!("Hypercall parameter {} out of range: {:?}", 
                                         stringify!($param), $value)
                        ).into());
                    }
                }
                "max" => {
                    if $value > $constraint {
                        return Err($crate::errors::HypervisorError::ExecutionFailed(
                            alloc::format!("Hypercall parameter {} exceeds maximum: {} > {}", 
                                         stringify!($param), $value, $constraint)
                        ).into());
                    }
                }
                "min" => {
                    if $value < $constraint {
                        return Err($crate::errors::HypervisorError::ExecutionFailed(
                            alloc::format!("Hypercall parameter {} below minimum: {} < {}", 
                                         stringify!($param), $value, $constraint)
                        ).into());
                    }
                }
                _ => {
                    compile_error!("Unknown validation check type");
                }
            }
        )+
    };
}

/// Generate flamegraph data for profiling
/// 
/// # Example
/// ```rust
/// flamegraph_sample!("vm_run_loop");
/// ```
#[macro_export]
macro_rules! flamegraph_sample {
    ($name:expr) => {{
        #[cfg(feature = "flamegraph")]
        {
            use std::sync::atomic::{AtomicU64, Ordering};
            static SAMPLE_COUNT: AtomicU64 = AtomicU64::new(0);
            
            let count = SAMPLE_COUNT.fetch_add(1, Ordering::Relaxed);
            if count % 100 == 0 {
                let backtrace = std::backtrace::Backtrace::capture();
                tracing::trace!(target: "flamegraph", "{}: {:?}", $name, backtrace);
            }
        }
    }};
}

/// Memory bandwidth profiling for I/O operations
/// 
/// # Example
/// ```rust
/// let bytes_transferred = profile_bandwidth!("disk_read", {
///     disk.read_at(offset, buffer)
/// })?;
/// ```
#[macro_export]
macro_rules! profile_bandwidth {
    ($operation:expr, $block:expr) => {{
        #[cfg(feature = "profiling")]
        {
            let start = std::time::Instant::now();
            let result = $block;
            let duration = start.elapsed();
            
            if let Ok(bytes) = &result {
                let bytes_val = *bytes as f64;
                let seconds = duration.as_secs_f64();
                let bandwidth_mbps = (bytes_val / (1024.0 * 1024.0)) / seconds;
                
                tracing::info!("{}: {:.2} MB/s ({} bytes in {:?})", 
                             $operation, bandwidth_mbps, bytes_val as u64, duration);
            }
            
            result
        }
        #[cfg(not(feature = "profiling"))]
        {
            $block
        }
    }};
}

/// CPU usage tracking for threads
/// 
/// # Example
/// ```rust
/// cpu_usage_start!("vcpu_thread");
/// // ... vcpu execution ...
/// cpu_usage_end!("vcpu_thread");
/// ```
#[macro_export]
macro_rules! cpu_usage_start {
    ($thread_name:expr) => {{
        #[cfg(feature = "profiling")]
        {
            thread_local! {
                static START_TIME: std::cell::Cell<Option<std::time::Instant>> = 
                    std::cell::Cell::new(None);
            }
            
            START_TIME.with(|time| {
                time.set(Some(std::time::Instant::now()));
            });
        }
    }};
}

#[macro_export]
macro_rules! cpu_usage_end {
    ($thread_name:expr) => {{
        #[cfg(feature = "profiling")]
        {
            thread_local! {
                static START_TIME: std::cell::Cell<Option<std::time::Instant>> = 
                    std::cell::Cell::new(None);
            }
            
            START_TIME.with(|time| {
                if let Some(start) = time.get() {
                    let duration = start.elapsed();
                    tracing::info!("Thread {} CPU time: {:?}", $thread_name, duration);
                    time.set(None);
                }
            });
        }
    }};
}