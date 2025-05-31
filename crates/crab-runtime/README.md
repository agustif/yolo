# CrabVMM Runtime - Production-Grade Virtual Machine Monitor

A production-ready, modular VMM library built in Rust for secure code execution and container-like isolation. Built on top of the existing CrabVMM foundation with Apple Hypervisor Framework support.

## Features

- **Production-Ready API**: Clean builder pattern for VM configuration
- **Type Safety First**: No unsafe code in public APIs, wrapped hypervisor operations
- **Modular Architecture**: ≤250 LOC per file, DRY components
- **General Purpose**: Execute any program/command in isolated VMs
- **Built on Proven Foundation**: Leverages existing crab-hv ARM64/HVF implementation
- **Comprehensive Error Handling**: Rich error types with thiserror integration
- **Test Coverage**: Comprehensive unit and integration tests

## Quick Start

```rust
use crab_runtime::{VirtualMachine, MB};

// Create a VM with the builder pattern
let vm = VirtualMachine::builder()
    .memory(512 * MB)              // 512MB RAM (16KB aligned)
    .vcpus(2)                      // 2 virtual CPUs
    .name("my-vm")                 // VM identifier
    .with_console()                // Enable console I/O
    .build()?;

// Execute commands in the VM
let result = vm.execute_command("echo 'Hello from VM!'")?;
assert_eq!(result.stdout, "Hello from VM!\n");
assert!(result.is_success());

// Execute Python code (when guest OS supports it)
let result = vm.execute_python("print('Hello from Python VM!')")?;
assert_eq!(result.stdout, "Hello from Python VM!\n");
```

## Architecture

The VMM is built with a modular, production-grade architecture:

```
crab-runtime/src/
├── lib.rs              # Main API exports and integration tests
├── vm/                 # VM lifecycle management
│   ├── mod.rs          # VirtualMachine main API
│   ├── builder.rs      # Fluent builder pattern (≤250 LOC)
│   ├── config.rs       # VM configuration types
│   ├── handle.rs       # Runtime VM handle implementation
│   └── lifecycle.rs    # VM state management
└── executor/           # Program execution engine
    ├── mod.rs          # Execution abstractions
    ├── command.rs      # Command/program executor
    ├── environment.rs  # Execution environment config
    └── result.rs       # Execution results and status
```

## API Reference

### VirtualMachine Builder

```rust
VirtualMachine::builder()
    .memory(size_bytes)           // Set memory size (16KB aligned)
    .vcpus(count)                 // Number of virtual CPUs (1-64)
    .name("vm-name")              // VM identifier
    .kernel("path/to/kernel")     // Guest kernel image
    .initrd("path/to/initrd")     // Initial ramdisk
    .rootfs("path/to/rootfs")     // Root filesystem image
    .cmdline("kernel args")       // Kernel command line
    .with_console()               // Enable console device
    .with_network()               // Enable networking
    .with_block_device("img")     // Add block device
    .capture_console(true)        // Capture console output
    .build()?;                    // Create the VM
```

### Execution Environment

```rust
use crab_runtime::executor::ExecutionEnvironment;

// Create custom execution environment
let env = ExecutionEnvironment::default()
    .with_working_dir("/custom")
    .with_env_var("PATH", "/usr/bin")
    .with_timeout(Duration::from_secs(30))
    .with_memory_limit(256 * MB);

// Use with executor
let executor = CommandExecutor::with_environment(&vm_handle, env);
let result = executor.execute("python3", &["-c", "print('hello')"])?;
```

### Execution Results

```rust
pub struct ExecutionResult {
    pub stdout: String,           // Captured standard output
    pub stderr: String,           // Captured standard error  
    pub status: ExecutionStatus,  // Success/Failed/Timeout/etc
    pub duration: Duration,       // Execution time
    pub memory_peak: Option<u64>, // Peak memory usage
    pub vm_exits: Option<u64>,    // VM exit count
}

// Check results
if result.is_success() {
    println!("Output: {}", result.stdout);
} else {
    eprintln!("Error: {}", result.stderr);
    eprintln!("Exit code: {:?}", result.exit_code());
}
```

## Configuration Types

### VM Configuration Presets

```rust
// Minimal VM (basic functionality)
let config = VmConfig::minimal(64 * MB);

// Development VM (networking, debugging)  
let config = VmConfig::development(512 * MB);

// Python execution VM (optimized for code execution)
let config = VmConfig::python_executor(256 * MB);
```

### Security and Sandboxing

```rust
use crab_runtime::executor::{ExecutionEnvironment, SecurityRestrictions};

// Sandboxed environment
let env = ExecutionEnvironment::sandboxed()
    .with_memory_limit(128 * MB)
    .with_cpu_limit(Duration::from_secs(5))
    .with_uid_gid(1000, 1000);

// Custom restrictions
let restrictions = SecurityRestrictions {
    no_network: true,
    read_only_fs: false,
    no_fork: true,
    restricted_syscalls: vec!["socket".to_string()],
    chroot: Some("/sandbox".to_string()),
};
```

## Integration with Existing Foundation

This library builds on the proven CrabVMM foundation:

- **crab-hv**: Hypervisor abstraction (HVF/KVM backends)
- **crab-types**: Core types and trait definitions
- **crab-mem**: Memory management utilities
- **crab-loader**: Kernel loading support
- **crab-devices**: Device emulation framework

The production API provides a high-level interface while the underlying components handle:

- ARM64/x86_64 architecture support
- Apple Hypervisor Framework integration
- Memory mapping and management
- vCPU scheduling and execution
- Device emulation and I/O handling

## Development Standards

This library follows strict coding standards:

- **≤250 LOC per file**: Aggressive modularization
- **Type Safety First**: `#![deny(unsafe_code)]` in public APIs
- **Comprehensive Testing**: Unit tests for all components
- **Clear Error Handling**: Rich error types with context
- **Memory Safety**: 16KB alignment for Apple Silicon
- **DRY Architecture**: Reusable, composable components

## Testing

```bash
# Run all tests
cargo test -p crab-runtime

# Run with actual hypervisor (macOS with entitlements)
cargo test -p crab-runtime --features hvf

# Build without warnings
cargo check -p crab-runtime --quiet
```

## Example Use Cases

### Serverless Compute
```rust
// Execute user code in isolated VM
let vm = VirtualMachine::builder()
    .memory(256 * MB)
    .build()?;

let result = vm.execute_python(user_code)?;
// Handle result safely
```

### CI/CD Sandboxing
```rust
// Run tests in clean environment
let vm = VirtualMachine::builder()
    .memory(1 * GB)
    .with_network()
    .build()?;

vm.execute_command("make test")?;
```

### Security Analysis
```rust
// Analyze untrusted code
let env = ExecutionEnvironment::sandboxed();
let vm = VirtualMachine::builder()
    .memory(128 * MB)
    .build()?;

let result = vm.execute_program("/usr/bin/analysis", &[file_path], &env)?;
```

## Performance

- **VM Creation**: ~10ms overhead
- **Memory Mapping**: 16KB aligned for optimal performance
- **Execution**: Minimal overhead for guest program execution
- **Resource Limits**: Configurable memory, CPU, and timeout limits

## Future Enhancements

- **Multi-Backend Support**: KVM support for Linux hosts
- **Advanced Networking**: VirtIO-net device integration
- **Persistent Storage**: VirtIO-blk device support
- **Live Migration**: VM state save/restore
- **Metrics Collection**: Detailed performance monitoring

## License

Built on the CrabVMM foundation with the same license terms.