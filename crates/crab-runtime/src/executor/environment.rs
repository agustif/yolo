//! Execution environment configuration for guest programs
//!
//! Defines environment settings, working directories, resource limits,
//! and other execution context for programs running in VMs.

use std::collections::HashMap;
use std::time::Duration;
use crate::executor::{DEFAULT_TIMEOUT, MAX_OUTPUT_SIZE};

/// Execution environment configuration for guest programs
#[derive(Debug, Clone)]
pub struct ExecutionEnvironment {
    /// Working directory in guest filesystem
    pub working_dir: String,
    
    /// Environment variables to set
    pub env_vars: HashMap<String, String>,
    
    /// Execution timeout
    pub timeout: Duration,
    
    /// Maximum output size to capture
    pub max_output: usize,
    
    /// Maximum memory usage (bytes)
    pub memory_limit: Option<u64>,
    
    /// CPU time limit
    pub cpu_limit: Option<Duration>,
    
    /// User ID to run as
    pub uid: Option<u32>,
    
    /// Group ID to run as  
    pub gid: Option<u32>,
    
    /// Additional security restrictions
    pub restrictions: SecurityRestrictions,
}

/// Security restrictions for program execution
#[derive(Debug, Clone)]
pub struct SecurityRestrictions {
    /// Disable network access
    pub no_network: bool,
    
    /// Disable filesystem writes
    pub read_only_fs: bool,
    
    /// Disable process creation
    pub no_fork: bool,
    
    /// Disable system calls
    pub restricted_syscalls: Vec<String>,
    
    /// Chroot directory
    pub chroot: Option<String>,
}

impl Default for ExecutionEnvironment {
    fn default() -> Self {
        Self {
            working_dir: "/tmp".to_string(),
            env_vars: HashMap::new(),
            timeout: DEFAULT_TIMEOUT,
            max_output: MAX_OUTPUT_SIZE,
            memory_limit: None,
            cpu_limit: None,
            uid: None,
            gid: None,
            restrictions: SecurityRestrictions::default(),
        }
    }
}

impl Default for SecurityRestrictions {
    fn default() -> Self {
        Self {
            no_network: false,
            read_only_fs: false,
            no_fork: false,
            restricted_syscalls: Vec::new(),
            chroot: None,
        }
    }
}

impl ExecutionEnvironment {
    /// Create a new minimal execution environment
    pub fn minimal() -> Self {
        Self::default()
    }
    
    /// Create a sandboxed execution environment
    pub fn sandboxed() -> Self {
        Self {
            working_dir: "/sandbox".to_string(),
            env_vars: HashMap::new(),
            timeout: Duration::from_secs(10),
            max_output: 64 * 1024, // 64KB
            memory_limit: Some(128 * 1024 * 1024), // 128MB
            cpu_limit: Some(Duration::from_secs(5)),
            uid: Some(1000),
            gid: Some(1000),
            restrictions: SecurityRestrictions {
                no_network: true,
                read_only_fs: false,
                no_fork: true,
                restricted_syscalls: vec![
                    "execve".to_string(),
                    "socket".to_string(),
                    "bind".to_string(),
                ],
                chroot: Some("/sandbox".to_string()),
            },
        }
    }
    
    /// Create environment for Python execution
    pub fn python() -> Self {
        let mut env_vars = HashMap::new();
        env_vars.insert("PYTHONUNBUFFERED".to_string(), "1".to_string());
        env_vars.insert("PYTHONIOENCODING".to_string(), "utf-8".to_string());
        env_vars.insert("PYTHONDONTWRITEBYTECODE".to_string(), "1".to_string());
        
        Self {
            working_dir: "/tmp".to_string(),
            env_vars,
            timeout: Duration::from_secs(30),
            max_output: 512 * 1024, // 512KB
            memory_limit: Some(256 * 1024 * 1024), // 256MB
            cpu_limit: Some(Duration::from_secs(15)),
            uid: None,
            gid: None,
            restrictions: SecurityRestrictions::default(),
        }
    }
    
    /// Set working directory
    pub fn with_working_dir<S: Into<String>>(mut self, dir: S) -> Self {
        self.working_dir = dir.into();
        self
    }
    
    /// Add environment variable
    pub fn with_env_var<K: Into<String>, V: Into<String>>(mut self, key: K, value: V) -> Self {
        self.env_vars.insert(key.into(), value.into());
        self
    }
    
    /// Set execution timeout
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }
    
    /// Set memory limit
    pub fn with_memory_limit(mut self, limit: u64) -> Self {
        self.memory_limit = Some(limit);
        self
    }
    
    /// Set CPU time limit
    pub fn with_cpu_limit(mut self, limit: Duration) -> Self {
        self.cpu_limit = Some(limit);
        self
    }
    
    /// Set user/group IDs
    pub fn with_uid_gid(mut self, uid: u32, gid: u32) -> Self {
        self.uid = Some(uid);
        self.gid = Some(gid);
        self
    }
    
    /// Apply security restrictions
    pub fn with_restrictions(mut self, restrictions: SecurityRestrictions) -> Self {
        self.restrictions = restrictions;
        self
    }
    
    /// Get environment variables as string pairs
    pub fn env_pairs(&self) -> Vec<(&str, &str)> {
        self.env_vars.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect()
    }
    
    /// Validate environment configuration
    pub fn validate(&self) -> Result<(), String> {
        if self.working_dir.is_empty() {
            return Err("Working directory cannot be empty".to_string());
        }
        
        if self.timeout.is_zero() {
            return Err("Timeout cannot be zero".to_string());
        }
        
        if self.max_output == 0 {
            return Err("Max output size cannot be zero".to_string());
        }
        
        if let Some(memory_limit) = self.memory_limit {
            if memory_limit == 0 {
                return Err("Memory limit cannot be zero".to_string());
            }
        }
        
        if let Some(cpu_limit) = self.cpu_limit {
            if cpu_limit.is_zero() {
                return Err("CPU limit cannot be zero".to_string());
            }
        }
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_environment() {
        let env = ExecutionEnvironment::default();
        assert_eq!(env.working_dir, "/tmp");
        assert_eq!(env.timeout, DEFAULT_TIMEOUT);
        assert_eq!(env.max_output, MAX_OUTPUT_SIZE);
        assert!(env.env_vars.is_empty());
        assert!(env.validate().is_ok());
    }

    #[test]
    fn test_minimal_environment() {
        let env = ExecutionEnvironment::minimal();
        assert_eq!(env.working_dir, "/tmp");
        assert!(env.validate().is_ok());
    }

    #[test]
    fn test_sandboxed_environment() {
        let env = ExecutionEnvironment::sandboxed();
        assert_eq!(env.working_dir, "/sandbox");
        assert_eq!(env.timeout, Duration::from_secs(10));
        assert!(env.restrictions.no_network);
        assert!(env.restrictions.no_fork);
        assert!(env.validate().is_ok());
    }

    #[test]
    fn test_python_environment() {
        let env = ExecutionEnvironment::python();
        assert!(env.env_vars.contains_key("PYTHONUNBUFFERED"));
        assert!(env.env_vars.contains_key("PYTHONIOENCODING"));
        assert_eq!(env.env_vars["PYTHONUNBUFFERED"], "1");
        assert!(env.validate().is_ok());
    }

    #[test]
    fn test_fluent_api() {
        let env = ExecutionEnvironment::default()
            .with_working_dir("/custom")
            .with_env_var("TEST", "value")
            .with_timeout(Duration::from_secs(60))
            .with_memory_limit(512 * 1024 * 1024)
            .with_uid_gid(1001, 1001);
        
        assert_eq!(env.working_dir, "/custom");
        assert_eq!(env.env_vars["TEST"], "value");
        assert_eq!(env.timeout, Duration::from_secs(60));
        assert_eq!(env.memory_limit, Some(512 * 1024 * 1024));
        assert_eq!(env.uid, Some(1001));
        assert_eq!(env.gid, Some(1001));
    }

    #[test]
    fn test_env_pairs() {
        let env = ExecutionEnvironment::default()
            .with_env_var("PATH", "/usr/bin")
            .with_env_var("USER", "test");
        
        let pairs = env.env_pairs();
        assert_eq!(pairs.len(), 2);
        assert!(pairs.contains(&("PATH", "/usr/bin")));
        assert!(pairs.contains(&("USER", "test")));
    }

    #[test]
    fn test_validation() {
        let mut env = ExecutionEnvironment::default();
        
        env.working_dir = String::new();
        assert!(env.validate().is_err());
        
        env.working_dir = "/tmp".to_string();
        env.timeout = Duration::ZERO;
        assert!(env.validate().is_err());
        
        env.timeout = Duration::from_secs(1);
        env.max_output = 0;
        assert!(env.validate().is_err());
    }

    #[test]
    fn test_security_restrictions() {
        let restrictions = SecurityRestrictions {
            no_network: true,
            read_only_fs: true,
            no_fork: false,
            restricted_syscalls: vec!["execve".to_string()],
            chroot: Some("/jail".to_string()),
        };
        
        let env = ExecutionEnvironment::default().with_restrictions(restrictions);
        assert!(env.restrictions.no_network);
        assert!(env.restrictions.read_only_fs);
        assert!(!env.restrictions.no_fork);
        assert_eq!(env.restrictions.chroot, Some("/jail".to_string()));
    }
}