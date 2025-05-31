//! VM execution engine for running commands and programs in guest OS
//!
//! Provides high-level APIs for executing programs within virtual machines
//! with stdout/stderr capture and result handling.

pub mod command;
pub mod result;
pub mod environment;

pub use command::CommandExecutor;
pub use result::{ExecutionResult, ExecutionStatus};
pub use environment::ExecutionEnvironment;

use crab_types::{CrabResult, CrabError};
use std::time::Duration;

/// Default execution timeout for commands
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

/// Maximum output size to capture (1MB)
pub const MAX_OUTPUT_SIZE: usize = 1024 * 1024;

/// Execute a command in the guest OS
///
/// # Arguments
/// * `vm_handle` - Active VM handle
/// * `command` - Shell command to execute
/// * `args` - Command arguments
pub fn execute_command(
    vm_handle: &dyn VmHandle,
    command: &str,
    args: &[&str],
) -> CrabResult<ExecutionResult> {
    let executor = CommandExecutor::new(vm_handle);
    executor.execute(command, args)
}

/// Execute a program with custom environment
///
/// # Arguments
/// * `vm_handle` - Active VM handle  
/// * `program` - Program path to execute
/// * `args` - Program arguments
/// * `env` - Execution environment settings
pub fn execute_program(
    vm_handle: &dyn VmHandle,
    program: &str,
    args: &[&str],
    env: &ExecutionEnvironment,
) -> CrabResult<ExecutionResult> {
    let executor = CommandExecutor::with_environment(vm_handle, env.clone());
    executor.execute(program, args)
}

/// VM handle trait for execution operations
pub trait VmHandle {
    /// Write data to VM console input
    fn write_console(&self, data: &[u8]) -> CrabResult<()>;
    
    /// Read data from VM console output with timeout
    fn read_console(&self, timeout: Duration) -> CrabResult<Vec<u8>>;
    
    /// Read console output until pattern or timeout
    fn read_until(&self, pattern: &[u8], timeout: Duration) -> CrabResult<Vec<u8>>;
    
    /// Check if VM is running
    fn is_running(&self) -> bool;
    
    /// Get VM ID for logging
    fn vm_id(&self) -> &str;
    
    /// Send interrupt signal to guest
    fn send_interrupt(&self) -> CrabResult<()>;
    
    /// Get current VM metrics
    fn metrics(&self) -> CrabResult<crate::vm::VmMetrics>;
}

#[cfg(test)]
mod tests {
    use super::*;
    
    struct MockVmHandle {
        running: bool,
        console_output: Vec<u8>,
        vm_id: String,
    }
    
    impl VmHandle for MockVmHandle {
        fn write_console(&self, _data: &[u8]) -> CrabResult<()> {
            Ok(())
        }
        
        fn read_console(&self, _timeout: Duration) -> CrabResult<Vec<u8>> {
            Ok(self.console_output.clone())
        }
        
        fn read_until(&self, _pattern: &[u8], _timeout: Duration) -> CrabResult<Vec<u8>> {
            Ok(self.console_output.clone())
        }
        
        fn is_running(&self) -> bool {
            self.running
        }
        
        fn vm_id(&self) -> &str {
            &self.vm_id
        }
        
        fn send_interrupt(&self) -> CrabResult<()> {
            Ok(())
        }
        
        fn metrics(&self) -> CrabResult<crate::vm::VmMetrics> {
            Ok(crate::vm::VmMetrics {
                uptime_ms: 1000,
                memory_usage: 64 * 1024 * 1024,
                cpu_usage_percent: 10.0,
                exit_count: 5,
                io_operations: 100,
            })
        }
    }

    #[test]
    fn test_mock_vm_handle() {
        let handle = MockVmHandle {
            running: true,
            console_output: b"Hello".to_vec(),
            vm_id: "test-vm".to_string(),
        };
        
        assert!(handle.is_running());
        assert_eq!(handle.vm_id(), "test-vm");
        
        let output = handle.read_console(Duration::from_secs(1)).unwrap();
        assert_eq!(output, b"Hello");
        
        assert!(handle.send_interrupt().is_ok());
        assert!(handle.metrics().is_ok());
    }
}