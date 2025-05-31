//! Console device emulation for memory-mapped I/O

use std::io::{self, Write};

/// Console device that handles memory-mapped writes
#[derive(Debug, Default)]
pub struct ConsoleDevice {
    /// Buffer for collecting output
    output_buffer: Vec<u8>,
}

impl ConsoleDevice {
    /// Create a new console device
    pub fn new() -> Self {
        Self {
            output_buffer: Vec::new(),
        }
    }

    /// Handle a memory write to the console device
    /// Returns true if the write was handled, false if it's not for this device
    pub fn handle_memory_write(&mut self, address: u64, data: u64, _size: u8) -> Result<bool, io::Error> {
        // Console device is at 0x10000000
        if address != 0x10000000 {
            return Ok(false);
        }

        // Extract the character from the write data
        let byte = (data & 0xff) as u8;
        
        if byte == 0 {
            // Null terminator - ignore
            return Ok(true);
        }
        
        if byte == b'\n' {
            // Newline - flush the buffer and print
            self.flush_output()?;
        } else {
            // Regular character - add to buffer
            self.output_buffer.push(byte);
        }

        Ok(true)
    }

    /// Flush any buffered output to stdout
    pub fn flush_output(&mut self) -> Result<(), io::Error> {
        if !self.output_buffer.is_empty() {
            // Convert buffer to string and print
            let output = String::from_utf8_lossy(&self.output_buffer);
            print!("{}", output);
            io::stdout().flush()?;
            self.output_buffer.clear();
        }
        println!(); // Add newline
        Ok(())
    }

    /// Get the current buffer contents (for testing)
    pub fn get_buffer(&self) -> &[u8] {
        &self.output_buffer
    }

    /// Clear the output buffer
    pub fn clear_buffer(&mut self) {
        self.output_buffer.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_console_device_creation() {
        let console = ConsoleDevice::new();
        assert!(console.get_buffer().is_empty());
    }

    #[test]
    fn test_memory_write_handling() {
        let mut console = ConsoleDevice::new();
        
        // Write to console address should be handled
        let result = console.handle_memory_write(0x10000000, b'H' as u64, 1);
        assert!(result.is_ok());
        assert!(result.unwrap());
        
        // Write to other address should not be handled
        let result = console.handle_memory_write(0x20000000, b'H' as u64, 1);
        assert!(result.is_ok());
        assert!(!result.unwrap());
    }

    #[test]
    fn test_character_buffering() {
        let mut console = ConsoleDevice::new();
        
        // Write some characters
        console.handle_memory_write(0x10000000, b'H' as u64, 1).unwrap();
        console.handle_memory_write(0x10000000, b'i' as u64, 1).unwrap();
        
        // Should be buffered
        assert_eq!(console.get_buffer(), b"Hi");
    }

    #[test]
    fn test_newline_flush() {
        let mut console = ConsoleDevice::new();
        
        // Write some characters
        console.handle_memory_write(0x10000000, b'H' as u64, 1).unwrap();
        console.handle_memory_write(0x10000000, b'i' as u64, 1).unwrap();
        
        // Write newline - should flush
        console.handle_memory_write(0x10000000, b'\n' as u64, 1).unwrap();
        
        // Buffer should be empty after flush
        assert!(console.get_buffer().is_empty());
    }
}