//! VM exit handling for Apple Hypervisor Framework

use crate::hvf::devices::console::ConsoleDevice;
use crab_types::{VmExit, GuestAddress};

/// Exit reason constants from Apple HVF
pub const HV_EXIT_REASON_CANCELED: u32 = 0;
pub const HV_EXIT_REASON_EXCEPTION: u32 = 1;
pub const HV_EXIT_REASON_VTIMER_ACTIVATED: u32 = 2;
pub const HV_EXIT_REASON_UNKNOWN: u32 = 3;

/// ARM64 exception class constants
pub const EC_DATA_ABORT_LOWER_EL: u64 = 0x24;
pub const EC_DATA_ABORT_SAME_EL: u64 = 0x25;

/// Exit information structure matching Apple's hv_vcpu_exit_t
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ExitInfo {
    pub reason: u32,
    pub exception_syndrome: u64,
    pub exception_virtual_address: u64,
    pub exception_physical_address: u64,
}

/// VM exit handler that processes exits and manages devices
pub struct ExitHandler {
    console: ConsoleDevice,
    exit_count: u64,
}

impl ExitHandler {
    /// Create a new exit handler
    pub fn new() -> Self {
        Self {
            console: ConsoleDevice::new(),
            exit_count: 0,
        }
    }

    /// Process a VM exit and return the appropriate VmExit
    pub fn handle_exit(&mut self, exit_info: ExitInfo) -> VmExit {
        self.exit_count += 1;

        match exit_info.reason {
            HV_EXIT_REASON_EXCEPTION => {
                self.handle_exception_exit(exit_info)
            }
            HV_EXIT_REASON_CANCELED => VmExit::Shutdown,
            HV_EXIT_REASON_VTIMER_ACTIVATED => VmExit::Interrupt { vector: 27 }, // ARM Generic Timer
            HV_EXIT_REASON_UNKNOWN => VmExit::Unknown { code: exit_info.reason },
            _ => VmExit::Unknown { code: exit_info.reason },
        }
    }

    /// Handle exception-type exits (memory access, etc.)
    fn handle_exception_exit(&mut self, exit_info: ExitInfo) -> VmExit {
        let syndrome = exit_info.exception_syndrome;
        let exception_class = (syndrome >> 26) & 0x3f;

        match exception_class {
            EC_DATA_ABORT_LOWER_EL | EC_DATA_ABORT_SAME_EL => {
                self.handle_data_abort(exit_info, syndrome)
            }
            _ => {
                // Other exceptions might be halt instructions or other system calls
                VmExit::Halt
            }
        }
    }

    /// Handle data abort (memory access) exceptions
    fn handle_data_abort(&mut self, exit_info: ExitInfo, syndrome: u64) -> VmExit {
        let is_write = (syndrome & (1 << 6)) != 0; // WnR bit
        let access_size = 1 << ((syndrome >> 22) & 0x3); // SAS field
        let fault_address = exit_info.exception_physical_address;

        // Check if this is a write to our console device
        if is_write && fault_address == 0x10000000 {
            // This would be a console write - for now we'll simulate it
            // In a real implementation, we'd need to get the data from the appropriate register
            VmExit::MemoryAccess {
                gpa: GuestAddress(fault_address),
                is_write,
                data_size: access_size as u8,
                data: Some(0x48), // Simulate 'H' character for now
            }
        } else {
            // Other memory access
            VmExit::MemoryAccess {
                gpa: GuestAddress(fault_address),
                is_write,
                data_size: access_size as u8,
                data: None,
            }
        }
    }

    /// Handle a memory access exit by processing device I/O
    pub fn handle_memory_access(&mut self, gpa: u64, is_write: bool, data: Option<u64>) -> Result<(), std::io::Error> {
        if is_write {
            if let Some(write_data) = data {
                self.console.handle_memory_write(gpa, write_data, 1)?;
            }
        }
        Ok(())
    }

    /// Get the number of exits processed
    pub fn exit_count(&self) -> u64 {
        self.exit_count
    }

    /// Flush any pending console output
    pub fn flush_console(&mut self) -> Result<(), std::io::Error> {
        self.console.flush_output()
    }

    /// Get mutable reference to console for testing
    pub fn console_mut(&mut self) -> &mut ConsoleDevice {
        &mut self.console
    }
}

impl Default for ExitHandler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_exit_handler_creation() {
        let handler = ExitHandler::new();
        assert_eq!(handler.exit_count(), 0);
    }

    #[test]
    fn test_canceled_exit() {
        let mut handler = ExitHandler::new();
        let exit_info = ExitInfo {
            reason: HV_EXIT_REASON_CANCELED,
            exception_syndrome: 0,
            exception_virtual_address: 0,
            exception_physical_address: 0,
        };

        let result = handler.handle_exit(exit_info);
        assert!(matches!(result, VmExit::Shutdown));
        assert_eq!(handler.exit_count(), 1);
    }

    #[test]
    fn test_memory_access_exit() {
        let mut handler = ExitHandler::new();
        let syndrome = (EC_DATA_ABORT_SAME_EL << 26) | (1 << 6); // Write access
        let exit_info = ExitInfo {
            reason: HV_EXIT_REASON_EXCEPTION,
            exception_syndrome: syndrome as u64,
            exception_virtual_address: 0x10000000,
            exception_physical_address: 0x10000000,
        };

        let result = handler.handle_exit(exit_info);
        if let VmExit::MemoryAccess { gpa, is_write, .. } = result {
            assert_eq!(gpa.raw_value(), 0x10000000);
            assert!(is_write);
        } else {
            panic!("Expected MemoryAccess exit");
        }
    }

    #[test]
    fn test_unknown_exit() {
        let mut handler = ExitHandler::new();
        let exit_info = ExitInfo {
            reason: 999, // Unknown reason
            exception_syndrome: 0,
            exception_virtual_address: 0,
            exception_physical_address: 0,
        };

        let result = handler.handle_exit(exit_info);
        if let VmExit::Unknown { code } = result {
            assert_eq!(code, 999);
        } else {
            panic!("Expected Unknown exit");
        }
    }
}