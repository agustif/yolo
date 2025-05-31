# Rust Micro-VMM Implementation Plan for macOS (Apple Silicon & Intel)

## Objectives & Overview

This plan outlines a single-binary Rust Virtual Machine Monitor (VMM) for macOS (supporting both Apple Silicon ARM64 and Intel x86_64) with an emphasis on minimal boot time and safe integration of unsafe code. We target a Firecracker-like MicroVM design – each process launches one lightweight VM with a minimal device model – to achieve fast startup (on the order of tens of milliseconds for the VMM and ~100ms to boot a Linux guest to userspace).

The VMM will be a self-contained, hardened binary that uses Apple's Hypervisor framework for CPU virtualization, Rust for memory-safe management of VM resources, and aggressively optimized boot path (paravirtualized boot, pre-configured devices, etc.) to minimize latency.

### Key Goals

- **Fast Boot Path**: Use PVH (Paravirtualized boot) on x86_64 to skip BIOS/UEFI and kernel decompression (directly boot an uncompressed ELF kernel), minimal device initialization, and coalesce or eliminate unnecessary delays.
- **Memory & I/O Optimizations**: Pre-map and align guest memory for quick access, utilize zero-copy I/O (e.g. vmnet framework for networking and mmap/preadv for disk) to avoid data copies, and batch or coalesce events like timer interrupts to reduce VM exits.
- **Safe use of Unsafe**: Encapsulate low-level unsafe operations (MMIO handling, raw pointer dereferences, vCPU register access) in well-audited abstractions, leveraging existing crates from rust-vmm (e.g. vm-memory, linux-loader, hypervisor bindings) where possible to maximize safety without sacrificing performance.
- **macOS Integration & Security**: Run as a normal user-space process on macOS with no root requirement, by using Apple's APIs with proper code signing and entitlements (e.g. the Hypervisor entitlement). The binary will be Hardened Runtime enabled, sandboxed only to the extent that still permits full VM operation (likely not using App Sandbox, but relying on entitlements for needed privileges), and Developer ID signed & notarized for distribution.
- **Deliverable Pipeline**: Provide a CI/CD setup to cross-compile the universal binary (x86_64 + arm64) using cargo-zigbuild, then perform code signing, notarization, and packaging so the VMM can be shipped as a standalone, secure macOS application.

## Architecture and Key Components

The micro-VMM will be structured into a small set of components, each optimized for minimal overhead. The primary components are: VM/Hypervisor Initialization, Guest Physical Memory Setup, Kernel Loader & Boot Configurator, Virtio Device Emulation, vCPU Threads & Execution Loop, and Guest Launch/Monitor.

The VMM will use a simple event-loop/thread model: a main thread for VM setup and I/O handling, and one thread per vCPU for running guest code (with minimal multiplexing to avoid latency). The design avoids heavy external dependencies – everything is built into one binary – and leverages Rust's ownership model to enforce isolation between the VM and host.

## Implementation Phases

### Phase 1: Core Infrastructure (COMPLETED)
- [x] Cargo workspace structure with strict layering
- [x] Basic crate scaffolding (crab-types, crab-hv, crab-mem, etc.)
- [x] Initial migration of VM creation, memory management, and kernel loading
- [x] Complete trait-based interfaces for abstraction layers
- [x] Macro system implementation for boilerplate reduction
- [x] thiserror integration for automatic error handling
- [x] Safety macros for guest memory access

### Phase 2: Minimal Working VMM (IN PROGRESS)
- [ ] VM Creation & Hypervisor Setup using `vm_exit_handler!` macro
- [ ] Guest Physical Memory Setup with `guest_ptr!` safety macros
- [ ] Kernel Loading & Boot Configuration with error handling macros
- [ ] vCPU execution loop using macro-generated exit dispatch
- [ ] Device emulation using `virtio_device!` macro system
- [ ] **Dual Backend Implementation**: FFI vs hv crate with benchmark validation
- [ ] **FFI Compliance Testing**: Automated ctest validation of C API bindings
- [ ] **Property-Based Testing**: Register access round-trip validation with proptest
- [ ] End-to-end Linux boot capability
- [ ] Integration tests for VM lifecycle and device interactions
- [ ] Profiling and benchmarking tools for performance validation

### Phase 3: Device Integration (MACRO-ENHANCED)
- [ ] Virtio-MMIO device framework using `virtio_device!` macro
- [ ] virtio-blk with `virtqueue_match!` and zero-copy I/O macros
- [ ] virtio-net with `virtio_mmio_registers!` and vmnet integration
- [ ] virtio-rng using standardized device macro patterns
- [ ] Device discovery with `mmio_handler!` macro system
- [ ] New macro: `device_lifecycle!` for standardized activation, reset, and teardown
- [ ] New macro: `guest_mem_safety!` for bounds checking and alignment validation

### Phase 4: Performance Optimization & Tooling
- [ ] Boot time optimization with `profile_span!` instrumentation
- [ ] Memory optimizations using guest memory safety macros
- [ ] Thread management with performance profiling macros
- [ ] VM exit optimization using `vm_exit_loop!` macro
- [ ] Zero-copy I/O with `profile_bandwidth!` measurement
- [ ] Comprehensive Backend Benchmarking Infrastructure
  - [ ] Criterion-based benchmarks comparing FFI vs high-level implementations
  - [ ] Per-backend performance gates with CI regression detection (5% threshold)
  - [ ] VM exit dispatch performance measurement with controlled MMIO exits
  - [ ] Memory mapping and register access benchmarks
  - [ ] pprof-rs integration for detailed profiling comparisons
  - [ ] Feature-gated backend comparison (`--features hvf` vs `--features kvm`)
  - [ ] Automated baseline saving and regression detection in CI

### Phase 5: Security, Quality & Distribution
- [ ] Comprehensive FFI and Backend Testing Strategy
  - [ ] Automated FFI binding validation with ctest for header compliance
    - [ ] crates/crab-hv-ffi-test with build.rs using gnzlbg/ctest
    - [ ] Parse hvf/ffi.rs against Hypervisor.framework headers
    - [ ] Fail fast on layout, type, or constant mismatches
  - [ ] Unit tests comparing FFI vs high-level crate implementations
    - [ ] Paired testing of create_vm(), create_vcpu(), run_vcpu()
    - [ ] Side-by-side validation of both raw FFI and safe wrapper results
    - [ ] Apple Silicon specific testing (16KB alignment, MAP_JIT)
  - [ ] Property-based testing of register access with proptest
    - [ ] Register ID and value round-trip validation
    - [ ] Cross-architecture register encoding verification
    - [ ] Fuzz testing of unsafe register access patterns
  - [ ] Mock testing of error paths with mockall
    - [ ] Error propagation validation with mocked FFI layer
    - [ ] Verification of ? and From trait implementations
  - [ ] Integration tests on macOS with proper entitlements
    - [ ] Real VM boot tests marked with #[ignore] for CI gating
    - [ ] sysctl kern.hv_support verification
    - [ ] Entitlement-gated test execution on self-hosted runners
  - [ ] Parameterized tests across backends with rstest/test-case
    - [ ] Backend-agnostic test generation for "ffi" vs "safe" vs "kvm"
    - [ ] Clear side-by-side coverage and divergence detection
- [ ] Multi-Backend Architecture Implementation
  - [ ] enum_dispatch-based zero-cost backend selection
  - [ ] Feature-gated compilation (hvf, kvm, mshv) with conditional modules
  - [ ] Shared trait definitions in traits/ subdirectory
  - [ ] Backend detection and capability discovery
- [ ] Fuzzing integration via crab-fuzz crate
- [ ] Sanitizer CI jobs (AddressSanitizer, ThreadSanitizer)
- [ ] Miri verification for unsafe code validation
- [ ] Code signing and entitlement integration
- [ ] Notarization pipeline with automation
- [ ] Universal binary creation with cargo-zigbuild
- [ ] Release automation via cargo-release

## Detailed Component Implementation

### VM Creation & Hypervisor Setup

**Implementation**: Use Apple's Hypervisor Framework (via Rust bindings) to create a VM instance. This is done at process start: call `hv_vm_create` (or the safe wrapper in a crate like `hypervisor` from rust-vmm) to initialize a VM for the current process. There can be only one VM per process, which fits our microVM model.

**Optimizations**:
- VM creation with default flags (no unnecessary tracing or debug features)
- Check hypervisor availability (`sysctl kern.hv_support`) early with clear error messages
- vCPU thread pinning to physical CPU cores where possible
- High Quality of Service (QoS) or real-time priority for vCPU threads to favor performance cores on Apple Silicon

**Safety**: Wrap hypervisor calls in safe Rust functions using existing safe wrapper crates. All hypervisor setup code runs at startup before guest code execution, enabling clean error reporting.

### Guest Physical Memory Setup

**Implementation**: Allocate guest RAM as a contiguous region of virtual memory in the VMM process and map it into the VM's guest-physical address space using a single mmap call. On Apple Silicon, ensure 16KiB alignment (CPU granule size) for `hv_vm_map` requirements.

**Key Requirements**:
- Use `MAP_JIT` flag for mapping executable memory in hardened runtime
- Include appropriate code-signing entitlements:
  - `com.apple.security.cs.allow-jit`
  - `com.apple.security.cs.allow-unsigned-executable-memory`

**Optimizations**:
- Prefault or lock guest memory to avoid runtime page-fault delays
- Touch each page or use `mlock` to commit pages before vCPU start
- Align for large pages/transparent hugepages where supported
- Single contiguous range to avoid multiple mapping calls

**Safety**: Centralize all unsafe memory accesses using the `guest_ptr!`, `guest_read!`, and `guest_write!` macro system with automatic bounds checking. Leverage `unsafe_guest!` macro for documented safety requirements.

### Kernel Loading & Boot Configuration

**x86_64 Implementation**: Adopt PVH boot protocol (Xen/HVM-style paravirtual boot) using rust-vmm's linux-loader crate. Load uncompressed ELF kernel (vmlinux) directly into guest memory, avoiding BIOS/bootloader overhead.

**ARM64 Implementation**: Load ARM64 Linux kernel Image into memory at expected address (commonly 0x80000). Generate minimal Device Tree Blob (DTB) describing CPUs, memory, and virtio devices.

**Optimizations**:
- Eliminate firmware and bootloaders entirely
- Use PVH on x86 to remove decompression and BIOS INT calls
- Minimal boot parameters and device enumeration
- Pre-configured devices to avoid runtime discovery

**Safety**: Use existing linux-loader library with `guest_copy_from_host!` and `guest_zero!` macros for safe memory operations. Validate all parameters using macro-generated bounds checking.

### Virtio Device Setup (virtio-blk & virtio-net)

**Implementation**: Implement virtio MMIO devices (not PCI) for simplicity. Allocate 4KB pages in guest memory for device MMIO registers at fixed guest physical addresses. Use trap-and-emulate via unmapped memory regions to handle device access.

**virtio-blk Features**:
- Block storage backed by disk image files
- Zero-copy I/O using `preadv`/`pwritev` directly to guest memory buffers
- `O_DIRECT` or `F_NOCACHE` on macOS to bypass filesystem cache
- Batch descriptor processing to reduce VM exits

**virtio-net Features**:
- Backend integration with Apple vmnet framework
- Shared (NAT) mode for networking without special privileges
- Zero-copy packet handling where possible
- Interrupt coalescing for high packet rates

**Optimizations**:
- Batch virtqueue processing to handle multiple descriptors per exit
- Coalesce timer interrupts and device notifications
- Pin device handling threads to specific cores
- Minimal feature negotiation (modern virtio 1.0 only)

**Safety**: Use `virtio_queue_validate!` macro for parameter validation and `guest_foreach!` for safe iteration over virtqueue descriptors. Leverage `virtio_interrupt!` with automatic rate limiting.

### vCPU Threads and Guest Execution Loop

**Implementation**: Each vCPU runs on a dedicated thread executing a simple loop:

```rust
loop {
    hv_vcpu_run(vcpu);  // Enter guest, run until exit
    let exit_reason = vcpu.check_exit();
    match exit_reason {
        ExitReason::MemAbort(gpa, access_type) => handle_mmio_or_pio(gpa, access_type),
        ExitReason::Exception(interrupt) => handle_interrupt_exit(),
        ExitReason::Hlt => break, // guest halted/shutdown
        ExitReason::Unknown => handle_other_exit(),
    }
}
```

**Thread Management Trade-offs**:

| Approach | Pros | Cons |
|----------|------|------|
| Raw OS Threads | Full scheduling control (affinity, priority), simple blocking model, no external dependencies | Manual lifecycle management, potentially harder coordination at scale |
| Thread Pool (Rayon) | Easy parallelism, automatic thread management | Not suited for long-running vCPU loops, difficult to pin threads, initial spawn overhead |

**Optimizations**:
- Minimize synchronization overhead in exit handling
- Use lock-free structures for vCPU/I-O thread communication
- Event-driven design with no busy-wait loops
- Real-time priority for vCPU threads where permitted

**Safety**: Handle all exit reasons correctly, including error conditions. Watch for exit storms and implement mitigation. Proper thread joining and resource cleanup on VM shutdown.

## Aggressive Boot-Time Optimizations

### Direct Boot Optimizations
- **PVH/EL1 Direct Boot**: Skip legacy bootloaders entirely
- **Pre-Parsed Kernel Images**: Support only known formats (ELF for x86, Image for ARM)
- **Minimal Device Model**: Present only essential devices (blk, net, console)
- **Pre-configured Device Discovery**: Use kernel cmdline or DTB to avoid runtime enumeration

### System-Level Optimizations
- **Coalesced Timer/Interrupt Handling**: Batch exits and merge notifications
- **Pinned & Priority Threads**: Affinitize vCPU threads to performance cores
- **MAP_JIT & Memory Permissions**: Minimize mprotect overhead with proper entitlements
- **Prefaulted Memory**: Touch all guest pages during setup to avoid runtime faults

### Target Metrics
- VMM initialization: <5ms
- Guest boot to userspace: <100ms
- VM exit rate: <1000 exits/sec during steady state
- Memory overhead: <10MB VMM resident size

## Memory Safety and Handling Unsafe Code

### Unsafe Code Containment Strategy
- **Guest Memory Access**: Centralize all raw pointer operations in `guest_memory` module with bounds checking
- **Memory-Mapped I/O**: Wrap hypervisor API calls in safe abstractions
- **vCPU Register Access**: Use safe wrappers from existing crates or carefully audited FFI
- **Synchronization**: Prefer Rust's safe threading primitives over custom atomic operations

### Safety Verification
- **Unit Testing**: Comprehensive tests for unsafe modules with property-based testing
- **Sanitizer Integration**: AddressSanitizer and ThreadSanitizer in testing builds
- **Miri Verification**: Use Miri for undefined behavior detection in memory modules
- **Code Review**: Rigorous review process for all unsafe blocks with safety comments

## macOS Security: Code Signing, Entitlements, and Sandboxing

### Required Entitlements

| Entitlement | Purpose | Notes |
|-------------|---------|-------|
| `com.apple.security.hypervisor` | Allows Hypervisor.framework usage | Required for any VM creation |
| `com.apple.vm.networking` | Allows vmnet framework access | Restricted entitlement, may require Apple approval |
| `com.apple.security.cs.allow-jit` | Permits writable+executable memory | Required for guest memory mapping |
| `com.apple.security.cs.allow-unsigned-executable-memory` | Allows executing unsigned code | Required for guest code execution |

### Security Model
- **No App Sandbox**: Distribute as Developer ID signed binary outside App Store
- **Hardened Runtime**: Enable with selective allowances via entitlements
- **Privilege Isolation**: Run as normal user process, no root requirements
- **Network Access**: Use vmnet framework in Shared/NAT mode

### Distribution Strategy
- **Code Signing**: Developer ID Application certificate with required entitlements
- **Notarization**: Apple notarization service integration for Gatekeeper compliance
- **Universal Binary**: Single binary supporting both x86_64 and ARM64

## Zero-Copy I/O Design

### Network Path (virtio-net + vmnet)
- Guest packet buffer → vmnet API → kernel network stack
- Minimize copies between guest memory and vmnet buffers
- Leverage vmnet's kernel-space packet processing

### Disk Path (virtio-blk + file I/O)
- Use `preadv`/`pwritev` with `O_DIRECT`/`F_NOCACHE` for direct guest memory access
- Scatter-gather I/O support via `iovec` for non-contiguous descriptors
- Avoid intermediate bounce buffers in VMM

### Performance Targets
- Network: Line-rate for vmnet NAT throughput
- Disk: Match host filesystem performance with <5% overhead
- Memory: Single-copy maximum for all I/O operations

## Observability and Performance Tuning

### Metrics Collection
- **Boot Time Tracking**: Instrument key phases from VM creation to guest userspace
- **Event Counters**: VM exits by type, device operations, I/O throughput
- **Resource Usage**: Memory consumption, thread utilization, exit frequency

### Profiling Integration
- **Flamegraph Support**: DTrace/Instruments integration for CPU profiling
- **Tracing Framework**: Lightweight event tracing for timeline analysis
- **Memory Profiling**: Allocations tracking and guest memory usage monitoring

### Performance Validation
- **CI Performance Tests**: Automated boot time regression detection
- **Benchmark Suite**: Standardized performance comparison framework
- **Profiling Automation**: Regular flamegraph generation for optimization guidance

## CI/CD Pipeline: Cross-Compilation, Code Signing, and Notarization

### Build Strategy
1. **Cross-Compilation**: Use `cargo-zigbuild` for universal binary creation on Linux runners
2. **Code Signing**: macOS runner with Developer ID certificate from GitHub Secrets
3. **Notarization**: Apple notary service integration with API keys
4. **Distribution**: Automated GitHub release creation with signed, notarized binaries

### Build Matrix
- **Linux (Cross-build)**: Compile universal binary with Zig toolchain
- **macOS (Sign & Test)**: Code signing, basic functionality verification
- **macOS (Notarize & Release)**: Notarization and release artifact creation

### Security Considerations
- Certificate and key management via encrypted GitHub Secrets
- Entitlements plist version control and validation
- Automated signature verification in CI pipeline

## Advanced Crate Architecture

### Safety & Quality Assurance Crates

**crab-fuzz** - Continuous Security Testing
- Fuzz targets for all MMIO handlers and guest memory operations
- libfuzzer harnesses via cargo-fuzz integration
- Sanitizer wrappers (AddressSanitizer, ThreadSanitizer, Miri)
- CI integration for continuous fuzzing with 1M+ executions per build

**crab-bench** - Performance Regression Prevention  
- Boot time benchmarks (VM creation to kernel printk)
- VM exit dispatch performance measurements
- Block/network I/O throughput validation
- Criterion-based benchmarks with CI performance gates
- Historical performance tracking and regression alerts

### Developer Experience Crates

**crab-completions** - Shell Integration
- Generate bash/zsh/fish completions from clap structs
- Embed completions in binary or expose via `--generate-completions`
- Automatic completion for file paths, device types, memory sizes

**crab-api** - Control Plane Integration
- HTTP/JSON API server for VM lifecycle management
- REST endpoints: `POST /vm/start`, `GET /vm/status`, `POST /vm/stop`
- Optional authentication, TLS, and rate limiting
- gRPC alternative for high-performance control plane integration

### Advanced Feature Crates

**crab-snapshot** - Fast VM Cloning
- Memory checkpointing with dirty-page tracking
- vCPU register state serialization
- Incremental snapshot deltas for space efficiency
- Sub-second restore times for rapid scaling and testing

**crab-plugin** - Dynamic Device Extension
- `device_plugin!` macro for runtime device registration
- Dynamic .so/.dylib loading for new VirtIO devices  
- Plugin discovery and version management
- Fallback to compile-time plugins for static builds

**crab-docs** - Interactive Documentation
- Mermaid diagram generation for architecture visualization
- ASCII sequence diagrams for VM lifecycle flows
- Interactive documentation with live examples

## Macro System Architecture

### Error Handling Macros (thiserror)
- Automatic `Display` and `From` implementations
- Transparent error chaining with context preservation
- Compile-time error message validation

### VM Exit Handling Macros  
- `vm_exit_handler!` - Pattern-matched exit dispatch
- `mmio_handler!` - Device MMIO access routing
- `vm_exit_loop!` - Exit storm protection with rate limiting

### VirtIO Device Macros
- `virtio_device!` - Complete device boilerplate generation
- `virtio_mmio_registers!` - Standard register layout handling  
- `virtqueue_match!` - Descriptor chain processing
- `virtio_setup!` - Queue and feature configuration

### Guest Memory Safety Macros
- `guest_ptr!` / `guest_ptr_mut!` - Bounds-checked pointer access
- `guest_read!` / `guest_write!` - Type-safe memory operations
- `guest_slice!` / `guest_slice_mut!` - Safe slice generation
- `guest_foreach!` - Iterator with automatic bounds validation
- `unsafe_guest!` - Documented unsafe operations

### Profiling & Observability Macros
- `profile_span!` - Lightweight performance measurement
- `timed_scope!` - Automatic duration logging
- `perf_counter!` - Performance metrics collection
- `profile_bandwidth!` - I/O throughput measurement

### Hypercall System Macros
- `hypercall_constants!` - Hypercall ID definitions
- `hypercall_dispatch!` - Guest-to-host call routing
- `hypercall_params!` - Parameter extraction and validation
- `hypercall_handler!` - Complete handler implementation

### CLI & Testing Macros
- `vmm_main!` - Standardized CLI application setup
- `vm_test!` - Integration test generation
- `static_init!` - Lazy static initialization

## Trade-offs and Design Decisions

### Architecture Decisions

| Decision | Chosen Approach | Alternative | Rationale |
|----------|----------------|-------------|-----------|
| Device Model | Virtio-MMIO | Virtio-PCI | Simpler implementation, no PCI bus emulation |
| Threading | Raw OS Threads | Thread Pool (Rayon) | Full scheduling control, real-time priority support |
| Memory Safety | Centralized Unsafe | Distributed Safe Wrappers | Easier auditing, clear safety boundaries |
| Boot Protocol | PVH (x86) / Direct (ARM) | BIOS/UEFI | Dramatic boot time improvement |
| Build System | Cargo + Zig Cross-compile | Native Multi-arch | Faster CI, consistent cross-compilation |

### Performance vs Safety Trade-offs
- **Zero-copy I/O**: Direct guest memory access with careful bounds checking
- **Real-time Scheduling**: vCPU priority elevation with host responsiveness consideration
- **Minimal Exit Handling**: Fast trap processing with comprehensive error handling
- **Memory Permissions**: JIT entitlements for performance with security documentation

## Development Workflow

### Macro-Enhanced TDD
1. **Plan**: Draft component interface using trait definitions
2. **Test-stub**: Generate tests using `vm_test!` and safety macros  
3. **Implement**: Use macro system for boilerplate reduction
4. **Refactor**: Apply macro patterns and performance optimizations
5. **Document**: Leverage `unsafe_guest!` for safety documentation
6. **Validate**: Use crab-bench and crab-fuzz for comprehensive testing

### Code Quality Standards
- **Unsafe Code**: Use `unsafe_guest!` macro with mandatory safety documentation
- **Performance**: Automated profiling via `profile_span!` and crab-bench
- **Integration**: Cross-platform testing with macro-generated test helpers
- **Security**: Continuous fuzzing via crab-fuzz and sanitizer integration
- **Error Handling**: Consistent thiserror-derived error types across all crates

### Success Metrics
- **Boot Performance**: <100ms guest boot time achieved
- **Safety Record**: Zero memory safety issues in production
- **Distribution**: Seamless installation without security warnings
- **Maintainability**: Clear component boundaries and minimal unsafe surface area

## Multi-Backend Architecture & Comprehensive Testing Strategy

### Backend Organization Structure

**Clean Separation with Feature-Gated Compilation**
```
crab-hv/
├── Cargo.toml            # Feature flags: hvf, kvm, mshv, ffi-direct
└── src/
    ├── lib.rs            # Re-exports traits and DefaultBackend type
    ├── backend.rs        # enum_dispatch<HypervisorBackend> + create_backend()
    ├── error.rs          # HypervisorError definitions with backend context
    ├── capability.rs     # Detect hv_support, sysctl, /dev/kvm availability
    ├── traits/
    │   ├── mod.rs        # Common trait definitions
    │   ├── hypervisor.rs # pub trait HypervisorBackend { … }
    │   ├── vm.rs         # pub trait VirtualMachine { … }
    │   └── vcpu.rs       # pub trait VirtualCpu { … }
    ├── hvf/
    │   ├── mod.rs        # HVF backend module
    │   ├── ffi.rs        # Raw FFI → safe wrappers with alignment validation
    │   ├── registers.rs  # RegID ↔ enum conversions (x86_64/aarch64)
    │   ├── hypervisor.rs # impl HypervisorBackend for HvfHypervisor
    │   ├── vm.rs         # impl VirtualMachine for HvfVm
    │   └── vcpu.rs       # impl VirtualCpu for HvfVcpu
    ├── kvm/              # KVM backend for Linux cross-platform testing
    │   ├── mod.rs        # KVM implementation stub
    │   └── linux.rs     # Future KVM support
    └── mock/             # Mock backend for unit testing
        ├── mod.rs        # Mock implementations
        └── hypervisor.rs # MockHypervisor for error path testing
```

### Zero-Cost Backend Dispatch

**enum_dispatch Integration**
```rust
// Cargo.toml
[dependencies]
enum_dispatch = "0.3"

// src/backend.rs
use enum_dispatch::enum_dispatch;
use crate::traits::HypervisorBackend;

#[enum_dispatch(HypervisorBackend)]
pub enum HypervisorImpl {
    #[cfg(feature = "hvf")] Hvf(hvf::HvfHypervisor),
    #[cfg(feature = "kvm")] Kvm(kvm::KvmHypervisor),
    #[cfg(feature = "mock")] Mock(mock::MockHypervisor),
}

pub fn create_hypervisor() -> Result<HypervisorImpl, HypervisorError> {
    #[cfg(feature = "hvf")]
    { 
        if capability::check_hvf_support() {
            return hvf::HvfHypervisor::new().map(HypervisorImpl::Hvf);
        }
    }
    #[cfg(all(not(feature = "hvf"), feature = "kvm"))]
    { 
        if capability::check_kvm_support() {
            return kvm::KvmHypervisor::new().map(HypervisorImpl::Kvm);
        }
    }
    #[cfg(feature = "mock")]
    { return Ok(HypervisorImpl::Mock(mock::MockHypervisor::new())); }
    
    Err(HypervisorError::NotAvailable)
}
```

### Comprehensive FFI Validation Strategy

**1. Automated FFI Binding Validation with ctest**
```
crates/crab-hv-ffi-test/
├── Cargo.toml           # ctest dependency
├── build.rs             # FFI header validation
└── src/
    ├── lib.rs           # Empty lib for ctest
    └── ffi_validation.rs # Generated compliance tests
```

**build.rs Implementation**
```rust
extern crate ctest;

fn main() {
    let mut cfg = ctest::TestGenerator::new();
    cfg.header("/Applications/Xcode.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk/System/Library/Frameworks/Hypervisor.framework/Headers/hv.h")
       .include("/Applications/Xcode.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk/System/Library/Frameworks/Hypervisor.framework/Headers")
       .flag("-target").flag("arm64-apple-macosx11.0")  // Apple Silicon support
       .flag("-target").flag("x86_64-apple-macosx11.0"); // Intel support
    
    cfg.generate("../crab-hv/src/hvf/ffi.rs", "src/ffi_validation.rs");
}
```

**2. Dual Implementation Testing Strategy**

**Unit Tests: FFI vs High-Level Crate Comparison**
```rust
#[cfg(test)]
mod dual_implementation_tests {
    use super::*;
    use test_case::test_case;
    use proptest::prelude::*;

    #[test_case("ffi")]
    #[test_case("hv_crate")]
    fn test_vm_creation_lifecycle(backend: &str) {
        match backend {
            "ffi" => {
                let vm = hvf::ffi::create_vm().expect("FFI VM creation");
                hvf::ffi::destroy_vm(vm).expect("FFI VM destruction");
            }
            "hv_crate" => {
                let vm = hv::Vm::new().expect("hv crate VM creation");
                drop(vm); // Automatic cleanup
            }
            _ => unreachable!(),
        }
    }

    #[test_case("ffi")]
    #[test_case("hv_crate")]
    fn test_vcpu_register_access(backend: &str) {
        let (vm, vcpu) = setup_test_vm_vcpu(backend);
        
        match backend {
            "ffi" => {
                hvf::ffi::set_register(vcpu, REG_PC, 0x1000).unwrap();
                let value = hvf::ffi::get_register(vcpu, REG_PC).unwrap();
                assert_eq!(value, 0x1000);
            }
            "hv_crate" => {
                vcpu.set_reg(hv::Reg::PC, 0x1000).unwrap();
                let value = vcpu.get_reg(hv::Reg::PC).unwrap();
                assert_eq!(value, 0x1000);
            }
            _ => unreachable!(),
        }
    }

    // Property-based testing for register access
    proptest! {
        #[test]
        fn register_roundtrip_property(
            reg_id in 0u8..32,
            test_value in any::<u64>()
        ) {
            let vcpu = setup_test_vcpu();
            
            // Test both implementations
            hvf::ffi::set_register(vcpu, reg_id.into(), test_value).unwrap();
            let ffi_result = hvf::ffi::get_register(vcpu, reg_id.into()).unwrap();
            
            let hv_vcpu = unsafe { hv::Vcpu::from_raw(vcpu) };
            hv_vcpu.set_reg(reg_id.into(), test_value).unwrap();
            let hv_result = hv_vcpu.get_reg(reg_id.into()).unwrap();
            
            prop_assert_eq!(ffi_result, test_value);
            prop_assert_eq!(hv_result, test_value);
            prop_assert_eq!(ffi_result, hv_result);
        }
    }

    // Apple Silicon specific alignment testing
    #[test]
    #[cfg(target_arch = "aarch64")]
    fn test_16kb_alignment_requirement() {
        let vm = hvf::ffi::create_vm().unwrap();
        
        // Test aligned mapping (should succeed)
        let aligned_addr = 0x10000; // 64KB aligned
        let result = hvf::ffi::map_memory(vm, aligned_addr, 0x4000, MAP_READ | MAP_WRITE);
        assert!(result.is_ok());
        
        // Test misaligned mapping (should fail on Apple Silicon)
        let misaligned_addr = 0x10001;
        let result = hvf::ffi::map_memory(vm, misaligned_addr, 0x4000, MAP_READ | MAP_WRITE);
        assert!(result.is_err());
    }
}
```

**3. Mock Testing for Error Paths**
```rust
use mockall::predicate::*;

mock! {
    HvfFfi {}
    trait HvfFfiApi {
        fn create_vm() -> Result<VmHandle, HypervisorError>;
        fn create_vcpu(&self, vm: VmHandle) -> Result<VcpuHandle, HypervisorError>;
        fn run_vcpu(&self, vcpu: VcpuHandle) -> Result<VmExit, HypervisorError>;
    }
}

#[test]
fn test_vm_creation_error_propagation() {
    let mut mock = MockHvfFfi::new();
    mock.expect_create_vm()
        .return_once(|| Err(HypervisorError::VmCreationFailed {
            details: "Insufficient privileges".to_string(),
            os_error: Some(-1),
        }));
    
    // Inject mock and verify error propagation
    let result = create_vm_with_ffi(&mock);
    assert!(matches!(result, Err(HypervisorError::VmCreationFailed { .. })));
}
```

**4. Integration Tests with Entitlements**
```rust
#[test]
#[ignore] // Only run on properly-signed macOS host
fn test_real_vm_boot_sequence() {
    // Verify hypervisor support
    assert!(std::process::Command::new("sysctl")
        .arg("kern.hv_support")
        .status().unwrap().success());
    
    // Create VM and test boot sequence
    let hv = create_hypervisor().unwrap();
    let vm = hv.create_vm().unwrap();
    vm.set_memory_size(64 * 1024 * 1024).unwrap(); // 64MB
    
    // Map test memory
    let test_memory = vec![0u8; 4096];
    vm.map_memory(
        GuestAddress(0x1000),
        test_memory.as_ptr() as *mut u8,
        4096
    ).unwrap();
    
    // Create vCPU and test execution
    let vcpu = vm.create_vcpu(VcpuId(0)).unwrap();
    vcpu.set_register(CpuRegister::InstructionPointer, 0x1000).unwrap();
    
    // Run until exit (should be immediate memory access)
    let exit = vcpu.run().unwrap();
    assert!(matches!(exit, VmExit::MemoryAccess { .. }));
}
```

### Benchmarking & Performance Validation

**Criterion-Based Backend Comparison**
```
crab-hv/benches/
├── backend_comparison.rs    # Cross-backend performance tests
├── register_access.rs       # Register operation benchmarks
├── memory_mapping.rs        # Memory operation benchmarks
└── vm_exit_dispatch.rs      # Exit handling performance
```

**Backend Performance Benchmarks**
```rust
use criterion::{criterion_group, criterion_main, Criterion, BenchmarkId};

fn bench_vm_creation_across_backends(c: &mut Criterion) {
    let mut group = c.benchmark_group("vm_creation");
    
    for backend in &["hvf_ffi", "hvf_safe", "mock"] {
        group.bench_with_input(
            BenchmarkId::new("create_destroy", backend),
            backend,
            |b, &backend| {
                b.iter(|| {
                    let hv = create_hypervisor_with_backend(backend).unwrap();
                    let vm = hv.create_vm().unwrap();
                    drop(vm);
                })
            },
        );
    }
    group.finish();
}

fn bench_register_access_performance(c: &mut Criterion) {
    let hv = create_hypervisor().unwrap();
    let vm = hv.create_vm().unwrap();
    let vcpu = vm.create_vcpu(VcpuId(0)).unwrap();
    
    c.bench_function("register_write", |b| {
        b.iter(|| {
            profile_span!("register_write", || {
                vcpu.set_register(CpuRegister::GeneralPurpose(0), 0x12345678)
                    .unwrap()
            })
        })
    });
    
    c.bench_function("register_read", |b| {
        b.iter(|| {
            profile_span!("register_read", || {
                vcpu.get_register(CpuRegister::GeneralPurpose(0))
                    .unwrap()
            })
        })
    });
}

fn bench_vm_exit_dispatch(c: &mut Criterion) {
    let (vm, vcpu) = setup_controlled_exit_scenario();
    
    c.bench_function("exit_dispatch", |b| {
        b.iter(|| {
            profile_span!("vm_exit", || {
                let exit = vcpu.run().unwrap();
                // Handle exit and prepare for next iteration
                handle_test_exit(exit).unwrap();
            })
        })
    });
}

criterion_group!(
    benches,
    bench_vm_creation_across_backends,
    bench_register_access_performance,
    bench_vm_exit_dispatch
);
criterion_main!(benches);
```

### CI/CD Integration Strategy

**Performance Gate Integration**
```yaml
# .github/workflows/backend-performance.yml
name: Backend Performance Validation

on: [push, pull_request]

jobs:
  benchmark:
    runs-on: macos-latest
    steps:
      - name: Run HVF benchmarks
        run: |
          cargo bench --features hvf -- --save-baseline=hvf
          
      - name: Run Mock benchmarks  
        run: |
          cargo bench --features mock -- --save-baseline=mock
          
      - name: Compare performance
        run: |
          cargo bench --features hvf -- --baseline=mock
          
      - name: Fail on regression
        run: |
          # Fail if HVF performance drops >5% vs mock
          python scripts/check_performance_regression.py --threshold=0.05
```

**FFI Validation in CI**
```yaml
  ffi_validation:
    runs-on: macos-latest
    steps:
      - name: Validate FFI bindings
        run: |
          cd crates/crab-hv-ffi-test
          cargo test --release
          
      - name: Generate compliance report
        run: |
          cargo test --release -- --nocapture > ffi_compliance_report.txt
```

### Performance Monitoring & Profiling

**pprof-rs Integration for Detailed Analysis**
```rust
use pprof::ProfilerGuard;

#[cfg(feature = "profiling")]
fn profile_vm_operations() -> Result<(), Box<dyn std::error::Error>> {
    let guard = pprof::ProfilerGuard::new(100)?;
    
    // Run VM operations
    let hv = create_hypervisor()?;
    let vm = hv.create_vm()?;
    
    for _ in 0..1000 {
        let vcpu = vm.create_vcpu(VcpuId(0))?;
        let _ = vcpu.run()?;
    }
    
    // Generate flamegraph
    if let Ok(report) = guard.report().build() {
        let file = std::fs::File::create("profile.svg")?;
        report.flamegraph(file)?;
    }
    
    Ok(())
}
```

### Success Criteria & Validation

**Performance Targets**
- FFI implementation within 2% of direct Hypervisor.framework calls
- High-level wrapper overhead <5% compared to FFI implementation  
- Zero regressions in CI performance gates
- Complete test coverage across all backend implementations

**Quality Gates**
- 100% FFI binding compliance via ctest validation
- Property-based testing passes for all register operations
- Integration tests pass on properly entitled macOS runners
- Mock testing covers all error propagation paths

## Future Enhancements

### Advanced Features (Post-MVP)
- **Snapshot/Resume**: Enhanced via crab-snapshot with incremental deltas
- **Memory Ballooning**: Dynamic management with guest memory macro safety
- **Multi-queue Virtio**: Parallel processing using `virtqueue_match!` patterns
- **vhost Acceleration**: Kernel-space acceleration with macro-wrapped FFI
- **Custom Device Models**: Plugin system via crab-plugin architecture
- **Live Migration**: VM state transfer with snapshot infrastructure

### Platform Extensions  
- **Linux Support**: KVM backend with shared macro system
- **Windows Support**: Hyper-V integration using macro abstractions
- **Container Integration**: OCI runtime with crab-api control plane
- **Kubernetes Integration**: CRI-compatible interface via crab-api
- **Cloud Integration**: AWS/GCP/Azure deployment automation

### Performance Optimizations
- **JIT Compilation**: Guest optimization with profiling macro integration
- **NUMA Awareness**: Memory topology using enhanced guest memory macros
- **SR-IOV Support**: Hardware passthrough via plugin architecture
- **Real-time Scheduling**: Deterministic latency with `profile_span!` measurement
- **Dynamic Optimization**: Runtime performance tuning via crab-bench feedback

---

## Conclusion

This roadmap outlines a comprehensive plan for building a production-grade Rust micro-VMM for macOS that combines the performance benefits of native virtualization with Rust's safety guarantees. By focusing on aggressive boot-time optimization, zero-copy I/O, and careful unsafe code management, we aim to create a VMM that matches or exceeds the performance of existing solutions while maintaining the security and reliability advantages of Rust.

The phased development approach ensures we can deliver value incrementally while building toward a fully-featured, production-ready virtualization platform. The emphasis on observability, automated testing, and security-first design provides a solid foundation for long-term maintenance and enhancement.