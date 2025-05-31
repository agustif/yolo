//! Guest code generation and writing for ARM64

use crate::hvf::HvfErrorCode;

/// Simplified ARM64 machine code for console device testing
/// This code:
/// 1. Loads console address (0x10000000) into x0
/// 2. Loads character 'H' (0x48) into w1
/// 3. Stores w1 to [x0] - triggers memory access exit
/// 4. Halts
pub const GUEST_CODE_ARM64: &[u32] = &[
    // mov x0, #0x10000000 (console address)
    0xd2a00000 | (0x1000 << 5), // movz x0, #0x1000, lsl #16
    
    // mov w1, #'H' (0x48)
    0x52000901, // mov w1, #0x48
    
    // str w1, [x0] (write to console - this will trigger the exit)
    0xb9000001, // str w1, [x0]
    
    // hlt #0 (halt)
    0xd4400000, // hlt #0
];

/// "Hello from VM!" string as bytes
pub const HELLO_STRING: &[u8] = b"Hello from VM!\n";

/// Console device memory address
pub const CONSOLE_DEVICE_ADDR: u64 = 0x10000000;

/// Guest code entry point (16KB aligned)
pub const GUEST_CODE_ADDR: u64 = 0x4000;

/// Convert ARM64 instructions to bytes for writing to memory
pub fn instructions_to_bytes(instructions: &[u32]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(instructions.len() * 4);
    for &instruction in instructions {
        bytes.extend_from_slice(&instruction.to_le_bytes());
    }
    bytes
}

/// Write guest code to VM memory
pub fn write_guest_code_to_vm<F>(writer: F) -> Result<(), HvfErrorCode>
where
    F: FnOnce(u64, &[u8]) -> Result<(), HvfErrorCode>,
{
    let code_bytes = instructions_to_bytes(GUEST_CODE_ARM64);
    writer(GUEST_CODE_ADDR, &code_bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_instruction_encoding() {
        let bytes = instructions_to_bytes(&[0xd4400000]); // hlt #0
        assert_eq!(bytes, vec![0x00, 0x00, 0x40, 0xd4]);
    }

    #[test]
    fn test_guest_code_size() {
        let bytes = instructions_to_bytes(GUEST_CODE_ARM64);
        assert_eq!(bytes.len(), GUEST_CODE_ARM64.len() * 4);
    }
}