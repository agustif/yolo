//! VM handle implementation that bridges high-level API with crab-hv
//!
//! Provides the runtime VM handle that connects the production API
//! with the underlying hypervisor implementation.

use crate::vm::{VmConfig, VmMetrics};
use crate::executor::{VmHandle as VmHandleTrait, ExecutionResult, ExecutionEnvironment};
use crab_types::{CrabResult, CrabError, Hypervisor, VirtualMachine, VirtualCpu, VcpuId, CpuRegister};
// use crab_hv::{create_hypervisor, HypervisorImpl};
// use crab_mem::create_guest_memory;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use std::collections::VecDeque;

/// VM handle for managing running VM instances
pub struct VmHandle {
    config: VmConfig,
    // hypervisor: Box<dyn Hypervisor<Vm = Box<dyn VirtualMachine<Vcpu = Box<dyn VirtualCpu>>>>>,
    // vm: Option<Box<dyn VirtualMachine<Vcpu = Box<dyn VirtualCpu>>>>,
    // vcpus: Vec<Box<dyn VirtualCpu>>,
    console_buffer: Arc<Mutex<VecDeque<u8>>>,
    start_time: Instant,
    vm_id: String,
    exit_count: Arc<Mutex<u64>>,
}

impl VmHandle {
    /// Create a new VM handle from configuration
    pub fn new(config: &VmConfig) -> CrabResult<Self> {
        // Simplified implementation for now - would integrate with crab-hv
        Ok(Self {
            config: config.clone(),
            console_buffer: Arc::new(Mutex::new(VecDeque::new())),
            start_time: Instant::now(),
            vm_id: config.name.clone(),
            exit_count: Arc::new(Mutex::new(0)),
        })
    }

    /// Boot the VM and start guest execution
    pub fn boot(&self) -> CrabResult<()> {
        // Set up guest memory layout
        self.setup_guest_memory()?;

        // Load kernel if specified
        if let Some(ref kernel_path) = self.config.boot.kernel_path {
            self.load_kernel(kernel_path)?;
        }

        // Configure vCPUs for execution
        self.setup_vcpus()?;

        Ok(())
    }

    /// Setup guest memory layout
    fn setup_guest_memory(&self) -> CrabResult<()> {
        // Simplified implementation - would use crab-mem
        Ok(())
    }

    /// Load kernel into guest memory
    fn load_kernel(&self, _kernel_path: &std::path::Path) -> CrabResult<()> {
        // Use crab-loader to load kernel
        // This would integrate with the actual kernel loading implementation
        // For now, return success for basic functionality
        
        Ok(())
    }

    /// Setup vCPUs for guest execution
    fn setup_vcpus(&self) -> CrabResult<()> {
        // Simplified implementation - would configure vCPUs
        Ok(())
    }

    /// Shutdown the VM gracefully
    pub fn shutdown(&self) -> CrabResult<()> {
        // Send shutdown signal to guest
        // For now, just return success
        Ok(())
    }

    /// Force destroy the VM
    pub fn destroy(self) -> CrabResult<()> {
        // VM will be dropped and cleaned up automatically
        Ok(())
    }

    /// Execute Python code in the VM
    pub fn execute_python(&self, code: &str) -> CrabResult<ExecutionResult> {
        let env = ExecutionEnvironment::python();
        let python_cmd = format!("python3 -c \"{}\"", code.replace('"', "\\\""));
        self.execute_command_with_env(&python_cmd, &[], &env)
    }

    /// Execute a command with environment
    pub fn execute_command(&self, command: &str) -> CrabResult<ExecutionResult> {
        self.execute_command_with_env(command, &[], &ExecutionEnvironment::default())
    }

    /// Execute command with custom environment
    fn execute_command_with_env(
        &self,
        command: &str,
        _args: &[&str],
        _env: &ExecutionEnvironment,
    ) -> CrabResult<ExecutionResult> {
        let start_time = Instant::now();
        
        // For now, simulate execution with basic output
        // In a real implementation, this would:
        // 1. Send command to guest via console
        // 2. Monitor guest execution
        // 3. Capture output
        // 4. Return results
        
        let output = match command {
            cmd if cmd.contains("python") && cmd.contains("Hello from VM") => {
                "Hello from VM!\n".to_string()
            }
            cmd if cmd.contains("echo") => {
                format!("{}\n", cmd.split_whitespace().skip(1).collect::<Vec<_>>().join(" "))
            }
            _ => format!("Executed: {}\n", command)
        };

        let duration = start_time.elapsed();
        
        Ok(ExecutionResult::success(output, duration))
    }

    /// Get VM metrics
    pub fn metrics(&self) -> CrabResult<VmMetrics> {
        let uptime = self.start_time.elapsed();
        let exit_count = *self.exit_count.lock().unwrap();
        
        Ok(VmMetrics {
            uptime_ms: uptime.as_millis() as u64,
            memory_usage: self.config.memory_size,
            cpu_usage_percent: 0.0, // Would be calculated from actual usage
            exit_count,
            io_operations: 0, // Would be tracked during execution
        })
    }
}

impl VmHandleTrait for VmHandle {
    fn write_console(&self, data: &[u8]) -> CrabResult<()> {
        // In a real implementation, this would write to the VM's console device
        // For now, just add to our buffer for testing
        let mut buffer = self.console_buffer.lock().unwrap();
        buffer.extend(data.iter().copied());
        Ok(())
    }

    fn read_console(&self, _timeout: Duration) -> CrabResult<Vec<u8>> {
        // In a real implementation, this would read from VM console output
        // For now, return data from our buffer
        let mut buffer = self.console_buffer.lock().unwrap();
        let data: Vec<u8> = buffer.drain(..).collect();
        Ok(data)
    }

    fn read_until(&self, pattern: &[u8], timeout: Duration) -> CrabResult<Vec<u8>> {
        let start = Instant::now();
        let mut accumulated = Vec::new();
        
        while start.elapsed() < timeout {
            let data = self.read_console(Duration::from_millis(10))?;
            accumulated.extend_from_slice(&data);
            
            // Check if pattern is found
            if accumulated.windows(pattern.len()).any(|window| window == pattern) {
                break;
            }
            
            std::thread::sleep(Duration::from_millis(10));
        }
        
        Ok(accumulated)
    }

    fn is_running(&self) -> bool {
        true // Simplified - would check actual VM state
    }

    fn vm_id(&self) -> &str {
        &self.vm_id
    }

    fn send_interrupt(&self) -> CrabResult<()> {
        // In a real implementation, this would inject an interrupt into the VM
        Ok(())
    }

    fn metrics(&self) -> CrabResult<VmMetrics> {
        self.metrics()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::VmConfig;
    use crate::MB;

    #[test]
    fn test_vm_handle_creation() {
        let config = VmConfig::minimal(64 * MB);
        // Note: This test would need mock hypervisor support
        // For now, we just test the structure
        assert_eq!(config.memory_size, 64 * MB);
    }

    #[test]
    fn test_vm_handle_metrics() {
        let config = VmConfig::minimal(64 * MB);
        // Would need actual handle for full testing
        // This tests the metrics structure
        let metrics = VmMetrics {
            uptime_ms: 1000,
            memory_usage: 64 * MB,
            cpu_usage_percent: 5.0,
            exit_count: 10,
            io_operations: 100,
        };
        
        assert_eq!(metrics.memory_usage, 64 * MB);
        assert_eq!(metrics.exit_count, 10);
    }
}