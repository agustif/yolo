//! Execution result types for command and Python code execution
//!
//! Provides structured types for capturing and handling execution results
//! from VM guest operations.

use std::time::Duration;
use serde::{Serialize, Deserialize};

/// Result of executing code or commands in a VM
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionResult {
    /// Standard output captured from execution
    pub stdout: String,
    
    /// Standard error captured from execution
    pub stderr: String,
    
    /// Exit status of the executed command
    pub status: ExecutionStatus,
    
    /// Time taken for execution
    pub duration: Duration,
    
    /// Maximum memory used during execution (bytes)
    pub memory_peak: Option<u64>,
    
    /// Number of VM exits during execution
    pub vm_exits: Option<u64>,
}

/// Execution status enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExecutionStatus {
    /// Execution completed successfully
    Success,
    
    /// Execution failed with exit code
    Failed(i32),
    
    /// Execution was killed due to timeout
    Timeout,
    
    /// Execution was killed due to resource limits
    ResourceLimit,
    
    /// VM crashed or became unresponsive
    VmCrash,
    
    /// Unknown execution state
    Unknown,
}

impl ExecutionResult {
    /// Create a new successful execution result
    pub fn success(stdout: String, duration: Duration) -> Self {
        Self {
            stdout,
            stderr: String::new(),
            status: ExecutionStatus::Success,
            duration,
            memory_peak: None,
            vm_exits: None,
        }
    }
    
    /// Create a new failed execution result
    pub fn failed(exit_code: i32, stderr: String, duration: Duration) -> Self {
        Self {
            stdout: String::new(),
            stderr,
            status: ExecutionStatus::Failed(exit_code),
            duration,
            memory_peak: None,
            vm_exits: None,
        }
    }
    
    /// Create a timeout execution result
    pub fn timeout(partial_output: String, duration: Duration) -> Self {
        Self {
            stdout: partial_output,
            stderr: "Execution timed out".to_string(),
            status: ExecutionStatus::Timeout,
            duration,
            memory_peak: None,
            vm_exits: None,
        }
    }
    
    /// Check if execution was successful
    pub fn is_success(&self) -> bool {
        matches!(self.status, ExecutionStatus::Success)
    }
    
    /// Check if execution failed
    pub fn is_failure(&self) -> bool {
        !self.is_success()
    }
    
    /// Get exit code if available
    pub fn exit_code(&self) -> Option<i32> {
        match self.status {
            ExecutionStatus::Failed(code) => Some(code),
            ExecutionStatus::Success => Some(0),
            _ => None,
        }
    }
    
    /// Get combined output (stdout + stderr)
    pub fn combined_output(&self) -> String {
        if self.stderr.is_empty() {
            self.stdout.clone()
        } else if self.stdout.is_empty() {
            self.stderr.clone()
        } else {
            format!("{}\n{}", self.stdout, self.stderr)
        }
    }
    
    /// Set memory peak usage
    pub fn with_memory_peak(mut self, peak_bytes: u64) -> Self {
        self.memory_peak = Some(peak_bytes);
        self
    }
    
    /// Set VM exit count
    pub fn with_vm_exits(mut self, exits: u64) -> Self {
        self.vm_exits = Some(exits);
        self
    }
    
    /// Get execution summary for logging
    pub fn summary(&self) -> String {
        match self.status {
            ExecutionStatus::Success => {
                format!("Success in {:?}, {} bytes output", 
                       self.duration, self.stdout.len())
            }
            ExecutionStatus::Failed(code) => {
                format!("Failed with exit code {} in {:?}", code, self.duration)
            }
            ExecutionStatus::Timeout => {
                format!("Timeout after {:?}", self.duration)
            }
            ExecutionStatus::ResourceLimit => {
                format!("Resource limit exceeded in {:?}", self.duration)
            }
            ExecutionStatus::VmCrash => {
                format!("VM crash after {:?}", self.duration)
            }
            ExecutionStatus::Unknown => {
                format!("Unknown status after {:?}", self.duration)
            }
        }
    }
}

impl std::fmt::Display for ExecutionStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ExecutionStatus::Success => write!(f, "Success"),
            ExecutionStatus::Failed(code) => write!(f, "Failed({})", code),
            ExecutionStatus::Timeout => write!(f, "Timeout"),
            ExecutionStatus::ResourceLimit => write!(f, "ResourceLimit"),
            ExecutionStatus::VmCrash => write!(f, "VmCrash"),
            ExecutionStatus::Unknown => write!(f, "Unknown"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_execution_result_success() {
        let result = ExecutionResult::success(
            "Hello World".to_string(),
            Duration::from_millis(100)
        );
        
        assert!(result.is_success());
        assert!(!result.is_failure());
        assert_eq!(result.exit_code(), Some(0));
        assert_eq!(result.stdout, "Hello World");
    }

    #[test]
    fn test_execution_result_failed() {
        let result = ExecutionResult::failed(
            1,
            "Error message".to_string(),
            Duration::from_millis(50)
        );
        
        assert!(!result.is_success());
        assert!(result.is_failure());
        assert_eq!(result.exit_code(), Some(1));
        assert_eq!(result.stderr, "Error message");
    }

    #[test]
    fn test_execution_result_timeout() {
        let result = ExecutionResult::timeout(
            "Partial".to_string(),
            Duration::from_secs(30)
        );
        
        assert!(result.is_failure());
        assert_eq!(result.status, ExecutionStatus::Timeout);
        assert_eq!(result.stdout, "Partial");
    }

    #[test]
    fn test_combined_output() {
        let mut result = ExecutionResult::success(
            "stdout content".to_string(),
            Duration::from_millis(10)
        );
        result.stderr = "stderr content".to_string();
        
        let combined = result.combined_output();
        assert!(combined.contains("stdout content"));
        assert!(combined.contains("stderr content"));
    }

    #[test]
    fn test_execution_status_display() {
        assert_eq!(ExecutionStatus::Success.to_string(), "Success");
        assert_eq!(ExecutionStatus::Failed(42).to_string(), "Failed(42)");
        assert_eq!(ExecutionStatus::Timeout.to_string(), "Timeout");
    }

    #[test]
    fn test_execution_result_with_metrics() {
        let result = ExecutionResult::success("output".to_string(), Duration::from_millis(100))
            .with_memory_peak(1024 * 1024)
            .with_vm_exits(42);
        
        assert_eq!(result.memory_peak, Some(1024 * 1024));
        assert_eq!(result.vm_exits, Some(42));
    }

    #[test]
    fn test_execution_summary() {
        let result = ExecutionResult::success("test".to_string(), Duration::from_millis(100));
        let summary = result.summary();
        assert!(summary.contains("Success"));
        assert!(summary.contains("4 bytes"));
        
        let failed = ExecutionResult::failed(1, "error".to_string(), Duration::from_millis(50));
        let summary = failed.summary();
        assert!(summary.contains("Failed with exit code 1"));
    }
}