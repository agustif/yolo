//! Command executor for running programs in guest OS
//!
//! Provides utilities for executing arbitrary commands and programs
//! within virtual machine guests with proper I/O handling.

use crate::executor::{VmHandle, ExecutionResult, ExecutionStatus, ExecutionEnvironment};
use crab_types::{CrabResult, CrabError};
use std::time::{Duration, Instant};

/// Command executor for guest program execution
pub struct CommandExecutor<'a> {
    vm_handle: &'a dyn VmHandle,
    environment: ExecutionEnvironment,
}

impl<'a> CommandExecutor<'a> {
    /// Create a new command executor with default environment
    pub fn new(vm_handle: &'a dyn VmHandle) -> Self {
        Self {
            vm_handle,
            environment: ExecutionEnvironment::default(),
        }
    }
    
    /// Create a command executor with custom environment
    pub fn with_environment(vm_handle: &'a dyn VmHandle, env: ExecutionEnvironment) -> Self {
        Self {
            vm_handle,
            environment: env,
        }
    }
    
    /// Execute a command with arguments
    ///
    /// # Arguments
    /// * `command` - Command/program to execute
    /// * `args` - Command line arguments
    ///
    /// # Returns
    /// Execution result with captured output and status
    pub fn execute(&self, command: &str, args: &[&str]) -> CrabResult<ExecutionResult> {
        if !self.vm_handle.is_running() {
            return Err(CrabError::VmNotRunning);
        }

        let start_time = Instant::now();
        
        // Validate environment before execution
        self.environment.validate()
            .map_err(|e| CrabError::InvalidConfiguration(e))?;

        // Build the full command line
        let cmd_line = self.build_command_line(command, args)?;
        
        // Execute the command
        match self.execute_command_line(&cmd_line, start_time) {
            Ok(result) => Ok(result),
            Err(e) => {
                let duration = start_time.elapsed();
                Ok(ExecutionResult::failed(-1, format!("Execution error: {}", e), duration))
            }
        }
    }
    
    /// Execute a shell script
    pub fn execute_script(&self, script: &str) -> CrabResult<ExecutionResult> {
        let start_time = Instant::now();
        
        if !self.vm_handle.is_running() {
            return Err(CrabError::VmNotRunning);
        }

        // Write script to temporary file and execute it
        let script_cmd = format!(
            "cd {} && cat << 'EOF' | sh\n{}\nEOF\n",
            self.environment.working_dir,
            script
        );
        
        self.execute_command_line(&script_cmd, start_time)
    }
    
    /// Build command line from command and arguments
    fn build_command_line(&self, command: &str, args: &[&str]) -> CrabResult<String> {
        let mut cmd_parts = Vec::new();
        
        // Change to working directory
        if !self.environment.working_dir.is_empty() {
            cmd_parts.push(format!("cd {}", shell_escape(&self.environment.working_dir)));
        }
        
        // Set environment variables
        let mut env_prefix = String::new();
        for (key, value) in &self.environment.env_vars {
            env_prefix.push_str(&format!("{}={} ", 
                shell_escape(key), shell_escape(value)));
        }
        
        // Apply resource limits if specified
        let mut limits_prefix = String::new();
        if let Some(cpu_limit) = self.environment.cpu_limit {
            limits_prefix.push_str(&format!("timeout {} ", cpu_limit.as_secs()));
        }
        
        // Build the actual command
        let mut full_command = env_prefix;
        full_command.push_str(&limits_prefix);
        full_command.push_str(&shell_escape(command));
        
        for arg in args {
            full_command.push(' ');
            full_command.push_str(&shell_escape(arg));
        }
        
        cmd_parts.push(full_command);
        
        // Add output redirection and error handling
        cmd_parts.push("echo \"__EXIT_CODE_$?__\"".to_string());
        
        Ok(cmd_parts.join(" && "))
    }
    
    /// Execute the formatted command line
    fn execute_command_line(&self, cmd_line: &str, start_time: Instant) -> CrabResult<ExecutionResult> {
        // Send command to VM console
        let cmd_bytes = format!("{}\n", cmd_line).into_bytes();
        self.vm_handle.write_console(&cmd_bytes)?;
        
        // Collect output with timeout
        let mut stdout_data = Vec::new();
        let mut stderr_data = Vec::new();
        let mut exit_code = 0;
        
        let timeout_deadline = start_time + self.environment.timeout;
        
        loop {
            let remaining_time = timeout_deadline.saturating_duration_since(Instant::now());
            if remaining_time.is_zero() {
                let duration = start_time.elapsed();
                let partial_output = String::from_utf8_lossy(&stdout_data).to_string();
                return Ok(ExecutionResult::timeout(partial_output, duration));
            }
            
            // Read console output
            match self.vm_handle.read_console(Duration::from_millis(100)) {
                Ok(data) => {
                    if data.is_empty() {
                        continue;
                    }
                    
                    // Check for exit code marker
                    let data_str = String::from_utf8_lossy(&data);
                    if let Some(exit_pos) = data_str.find("__EXIT_CODE_") {
                        let exit_part = &data_str[exit_pos..];
                        if let Some(end_pos) = exit_part.find("__") {
                            if end_pos > 12 { // "__EXIT_CODE_".len()
                                let code_str = &exit_part[12..end_pos];
                                exit_code = code_str.parse().unwrap_or(-1);
                                
                                // Add everything before exit marker to output
                                let output_part = &data_str[..exit_pos];
                                stdout_data.extend_from_slice(output_part.as_bytes());
                                break;
                            }
                        }
                    }
                    
                    stdout_data.extend_from_slice(&data);
                    
                    // Check output size limit
                    if stdout_data.len() > self.environment.max_output {
                        stdout_data.truncate(self.environment.max_output);
                        stderr_data.extend_from_slice(b"Output truncated due to size limit");
                        break;
                    }
                }
                Err(_) => {
                    // Continue on read errors, might be temporary
                    std::thread::sleep(Duration::from_millis(10));
                }
            }
        }
        
        let duration = start_time.elapsed();
        let stdout = String::from_utf8_lossy(&stdout_data).trim().to_string();
        let stderr = String::from_utf8_lossy(&stderr_data).to_string();
        
        let status = if exit_code == 0 {
            ExecutionStatus::Success
        } else {
            ExecutionStatus::Failed(exit_code)
        };
        
        Ok(ExecutionResult {
            stdout,
            stderr,
            status,
            duration,
            memory_peak: None,
            vm_exits: None,
        })
    }
}

/// Escape shell arguments to prevent injection
fn shell_escape(arg: &str) -> String {
    if arg.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-' || c == '.' || c == '/') {
        arg.to_string()
    } else {
        format!("'{}'", arg.replace('\'', "'\"'\"'"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::executor::VmHandle;
    use crate::vm::VmMetrics;
    use std::sync::{Arc, Mutex};

    struct MockVmHandle {
        running: bool,
        console_input: Arc<Mutex<Vec<u8>>>,
        console_output: Vec<u8>,
    }

    impl MockVmHandle {
        fn new() -> Self {
            Self {
                running: true,
                console_input: Arc::new(Mutex::new(Vec::new())),
                console_output: b"test output\n__EXIT_CODE_0__".to_vec(),
            }
        }
    }

    impl VmHandle for MockVmHandle {
        fn write_console(&self, data: &[u8]) -> CrabResult<()> {
            self.console_input.lock().unwrap().extend_from_slice(data);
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
            "test-vm"
        }
        
        fn send_interrupt(&self) -> CrabResult<()> {
            Ok(())
        }
        
        fn metrics(&self) -> CrabResult<VmMetrics> {
            Ok(VmMetrics {
                uptime_ms: 1000,
                memory_usage: 64 * 1024 * 1024,
                cpu_usage_percent: 10.0,
                exit_count: 5,
                io_operations: 100,
            })
        }
    }

    #[test]
    fn test_command_executor_creation() {
        let handle = MockVmHandle::new();
        let executor = CommandExecutor::new(&handle);
        assert_eq!(executor.environment.working_dir, "/tmp");
    }

    #[test]
    fn test_execute_simple_command() {
        let handle = MockVmHandle::new();
        let executor = CommandExecutor::new(&handle);
        
        let result = executor.execute("echo", &["hello"]).unwrap();
        assert!(result.is_success());
        assert!(result.stdout.contains("test output"));
    }

    #[test]
    fn test_shell_escape() {
        assert_eq!(shell_escape("simple"), "simple");
        assert_eq!(shell_escape("with space"), "'with space'");
        assert_eq!(shell_escape("with'quote"), "'with'\"'\"'quote'");
    }

    #[test]
    fn test_execute_with_environment() {
        let handle = MockVmHandle::new();
        let env = ExecutionEnvironment::default()
            .with_working_dir("/home/user")
            .with_env_var("TEST", "value");
        
        let executor = CommandExecutor::with_environment(&handle, env);
        let result = executor.execute("printenv", &["TEST"]).unwrap();
        assert!(result.is_success());
    }

    #[test]
    fn test_execute_script() {
        let handle = MockVmHandle::new();
        let executor = CommandExecutor::new(&handle);
        
        let script = "echo 'Hello'\necho 'World'";
        let result = executor.execute_script(script).unwrap();
        assert!(result.is_success());
    }

    #[test]
    fn test_vm_not_running() {
        let mut handle = MockVmHandle::new();
        handle.running = false;
        
        let executor = CommandExecutor::new(&handle);
        let result = executor.execute("echo", &["test"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_build_command_line() {
        let handle = MockVmHandle::new();
        let env = ExecutionEnvironment::default()
            .with_working_dir("/custom")
            .with_env_var("VAR", "value");
        
        let executor = CommandExecutor::with_environment(&handle, env);
        let cmd_line = executor.build_command_line("ls", &["-la"]).unwrap();
        
        assert!(cmd_line.contains("cd /custom"));
        assert!(cmd_line.contains("VAR=value"));
        assert!(cmd_line.contains("ls -la"));
    }
}