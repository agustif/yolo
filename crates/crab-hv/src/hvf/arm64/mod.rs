//! ARM64-specific implementations for Apple Hypervisor Framework

pub mod guest_code;
pub mod setup;

// Re-export main ARM64 utilities
pub use guest_code::{
    GUEST_CODE_ARM64, HELLO_STRING, CONSOLE_DEVICE_ADDR, GUEST_CODE_ADDR,
    instructions_to_bytes, write_guest_code_to_vm
};
pub use setup::{
    setup_simple_execution, setup_basic_cpu_state, set_cpu_mode, set_program_counter,
    set_exception_vector_base, setup_stack_pointers, setup_default_stack_pointers,
    enable_debug_trapping, get_cpu_mode, get_program_counter, validate_vcpu_setup,
    cpu_modes, memory_layout
};