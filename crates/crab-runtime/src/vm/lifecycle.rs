//! VM lifecycle management for production VMM
//!
//! Handles VM state transitions, startup/shutdown sequences,
//! and lifecycle event management.

use crate::vm::{VmConfig, VmHandle};
use crab_types::{CrabError, CrabResult};
use std::time::{Duration, Instant};

/// VM lifecycle states
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VmState {
    /// VM is created but not started
    Created,
    /// VM is booting
    Booting,
    /// VM is running normally
    Running,
    /// VM is paused
    Paused,
    /// VM is shutting down
    Shutting,
    /// VM is stopped
    Stopped,
    /// VM encountered an error
    Error,
}

/// VM lifecycle manager
pub struct VmLifecycle {
    state: VmState,
    config: VmConfig,
    start_time: Option<Instant>,
    shutdown_timeout: Duration,
}

impl VmLifecycle {
    /// Create new lifecycle manager
    pub fn new(config: VmConfig) -> Self {
        Self {
            state: VmState::Created,
            config,
            start_time: None,
            shutdown_timeout: Duration::from_secs(30),
        }
    }

    /// Get current VM state
    pub fn state(&self) -> VmState {
        self.state
    }

    /// Start VM boot sequence
    pub fn start(&mut self, handle: &mut VmHandle) -> CrabResult<()> {
        match self.state {
            VmState::Created | VmState::Stopped => {
                self.state = VmState::Booting;
                handle.boot()?;
                self.state = VmState::Running;
                self.start_time = Some(Instant::now());
                Ok(())
            }
            _ => Err(CrabError::InvalidVmState(format!(
                "Cannot start VM in state {:?}",
                self.state
            ))),
        }
    }

    /// Pause VM execution
    pub fn pause(&mut self) -> CrabResult<()> {
        match self.state {
            VmState::Running => {
                self.state = VmState::Paused;
                Ok(())
            }
            _ => Err(CrabError::InvalidVmState(format!(
                "Cannot pause VM in state {:?}",
                self.state
            ))),
        }
    }

    /// Resume VM execution
    pub fn resume(&mut self) -> CrabResult<()> {
        match self.state {
            VmState::Paused => {
                self.state = VmState::Running;
                Ok(())
            }
            _ => Err(CrabError::InvalidVmState(format!(
                "Cannot resume VM in state {:?}",
                self.state
            ))),
        }
    }

    /// Shutdown VM gracefully
    pub fn shutdown(&mut self, handle: &VmHandle) -> CrabResult<()> {
        match self.state {
            VmState::Running | VmState::Paused => {
                self.state = VmState::Shutting;
                handle.shutdown()?;
                self.state = VmState::Stopped;
                Ok(())
            }
            _ => Err(CrabError::InvalidVmState(format!(
                "Cannot shutdown VM in state {:?}",
                self.state
            ))),
        }
    }

    /// Force destroy VM
    pub fn destroy(mut self, handle: VmHandle) -> CrabResult<()> {
        self.state = VmState::Stopped;
        handle.destroy()
    }

    /// Get VM uptime
    pub fn uptime(&self) -> Option<Duration> {
        self.start_time.map(|start| start.elapsed())
    }

    /// Check if VM is running
    pub fn is_running(&self) -> bool {
        matches!(self.state, VmState::Running)
    }

    /// Check if VM can accept commands
    pub fn can_execute(&self) -> bool {
        matches!(self.state, VmState::Running)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::VmConfig;
    use crate::MB;

    #[test]
    fn test_lifecycle_creation() {
        let config = VmConfig::minimal(64 * MB);
        let lifecycle = VmLifecycle::new(config);
        assert_eq!(lifecycle.state(), VmState::Created);
        assert!(!lifecycle.is_running());
        assert!(!lifecycle.can_execute());
    }

    #[test]
    fn test_state_transitions() {
        let config = VmConfig::minimal(64 * MB);
        let mut lifecycle = VmLifecycle::new(config);

        // Test invalid transitions
        assert!(lifecycle.pause().is_err());
        assert!(lifecycle.resume().is_err());
    }

    #[test]
    fn test_uptime() {
        let config = VmConfig::minimal(64 * MB);
        let lifecycle = VmLifecycle::new(config);
        assert!(lifecycle.uptime().is_none());
    }
}
