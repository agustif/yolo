# Crab-HV Implementation Tasks

## Overview
Production-grade Apple Hypervisor.framework integration with trait-based abstractions for cross-platform VMM support.

## Research Findings & Implementation Notes

### Apple Hypervisor Framework Specifics
- **Entitlements Required**: `com.apple.security.hypervisor` mandatory for any HVF usage
- **Memory Requirements**: All guest memory must be allocated with MAP_JIT on ARM64
- **Thread Limitations**: Each vCPU must run on its own dedicated OS thread
- **One VM Per Process**: HVF allows only one VM instance per process
- **ARM64 Alignment**: Memory must be 16KB aligned on Apple Silicon
- **Register Access**: Different register sets between Intel (x86_64) and Apple Silicon (AArch64)

### Existing Rust Ecosystem
- **hypervisor crate (v0.0.8)**: Hardware-accelerated virtualization on OS X (older, x86 focused)
- **applevisor crate (v0.1.3)**: Modern Rust bindings for Apple Silicon Hypervisor Framework
- **hv crate (v0.1.2)**: High-level Rust bindings to Hypervisor Framework from cloud-hypervisor team
- **kvm-bindings/kvm-ioctls**: Linux KVM support from rust-vmm project
- **vm-memory**: Standard guest memory management from rust-vmm
- **linux-loader**: Cross-platform kernel loading support

#### Dual Backend Implementation Strategy
- **Primary: Direct FFI Implementation**: Raw Hypervisor.framework bindings for maximum performance
  - Custom safe wrappers with comprehensive error handling
  - Direct control over memory alignment (16KB on Apple Silicon)
  - Zero overhead abstractions with explicit unsafe boundaries
- **Secondary: `hv` Crate Integration**: High-level bindings for comparison benchmarking
  - API Pattern: `hv::Vm::new() -> vm.create_cpu() -> cpu.run()` lifecycle
  - Error conversion: `hv` crate errors → `HypervisorError` with context preservation
  - Performance baseline: Measure overhead vs direct FFI implementation
- **Backend Selection**: enum_dispatch-based zero-cost abstraction
  - Feature flags: `hvf-ffi` (direct), `hvf-safe` (hv crate), `mock` (testing)
  - Runtime capability detection with fallback chains
  - Compile-time backend selection for optimal performance
- **Reference Implementation**: Use `applevisor` patterns for Apple Silicon optimizations

### Known Gotchas & Challenges
- **Exit Handling**: HVF exit reasons differ significantly from KVM
- **Register Mapping**: x86_64 vs AArch64 register differences require careful abstraction
- **Memory Protection**: W^X enforcement requires careful MAP_JIT usage
- **Interrupt Injection**: HVF has different interrupt delivery mechanisms
- **Time Handling**: No built-in timer virtualization like KVM
- **Debugging**: Limited debugging support compared to QEMU/KVM
- **Error Codes**: HVF returns kern_return_t codes that need translation

### Performance Considerations
- **Exit Overhead**: HVF exits are heavier than KVM (expect 2-3x overhead)
- **Memory Mapping**: Large memory regions perform better than many small ones
- **Register Access**: Batched register operations reduce syscall overhead
- **Timer Frequency**: Avoid high-frequency timer exits for performance

### Cross-Platform Strategy
- **Conditional Compilation**: Feature flags for hvf vs kvm backends
- **Trait Abstraction**: Hide backend differences behind common traits
- **Error Mapping**: Standardized error types across backends
- **Testing**: Mock backends for unit testing across platforms

## Architecture Goals
- Safe wrappers over unsafe Hypervisor.framework FFI calls
- Trait-based design for multiple hypervisor backends (HVF, KVM future)
- Zero-cost abstractions with compile-time backend selection
- Integration with crab-types macro system for exit handling
- Comprehensive error handling with detailed context

## File Structure Plan

```
src/
├── lib.rs                    # Crate entry point, re-exports
├── traits/
│   ├── mod.rs               # Trait definitions module
│   ├── hypervisor.rs        # Hypervisor trait implementation
│   ├── vm.rs               # VirtualMachine trait implementation  
│   └── vcpu.rs             # VirtualCpu trait implementation
├── hvf/
│   ├── mod.rs              # Apple HVF backend module
│   ├── hypervisor.rs       # HVF Hypervisor implementation
│   ├── vm.rs               # HVF VM implementation
│   ├── vcpu.rs             # HVF vCPU implementation
│   ├── ffi.rs              # Safe FFI wrappers for Hypervisor.framework
│   └── registers.rs        # Register access implementations
├── kvm/
│   ├── mod.rs              # KVM backend module (future)
│   └── stub.rs             # KVM placeholder implementation
├── error.rs                # Hypervisor-specific error types
├── capability.rs           # Hypervisor capability detection
└── backend.rs              # Backend selection and dispatch
```

## Implementation Tasks

### Phase 1: Core Infrastructure
- [ ] **lib.rs**: Crate entry point with feature-gated re-exports
- [ ] **error.rs**: Hypervisor-specific error types using thiserror
- [ ] **capability.rs**: System capability detection for hypervisor availability

### Phase 2: Trait Definitions  
- [ ] **traits/hypervisor.rs**: Core Hypervisor trait with backend abstraction
- [ ] **traits/vm.rs**: VirtualMachine trait for VM lifecycle management
- [ ] **traits/vcpu.rs**: VirtualCpu trait for vCPU operations and exit handling

### Phase 3: HVF Backend Implementation
- [ ] **hvf/ffi.rs**: Safe wrappers over Hypervisor.framework FFI calls
- [ ] **hvf/registers.rs**: Register access with architecture-specific handling
- [ ] **hvf/hypervisor.rs**: HVF implementation of Hypervisor trait
- [ ] **hvf/vm.rs**: HVF implementation of VirtualMachine trait
- [ ] **hvf/vcpu.rs**: HVF implementation of VirtualCpu trait with exit dispatch

### Phase 4: Backend Selection
- [ ] **backend.rs**: Compile-time backend selection and dynamic dispatch enum
- [ ] Integration with vm_exit_handler! macro for clean exit processing
- [ ] Cross-platform compatibility layer

### Phase 5: Testing & Validation
- [ ] Unit tests for each module with mock backends
- [ ] Integration tests for VM creation and basic operations
- [ ] Property-based tests for register access and state consistency
- [ ] Performance benchmarks for exit handling overhead

## Detailed Implementation Plan

### Core Error Types (error.rs)
```rust
#[derive(Debug, Error)]
pub enum HypervisorError {
    #[error("Hypervisor not available: {reason}")]
    NotAvailable { reason: String },
    
    #[error("VM creation failed: {details}")]
    VmCreationFailed { details: String, os_error: Option<i32> },
    
    #[error("vCPU operation failed: {operation}: {details}")]
    VcpuError { operation: String, details: String },
    
    #[error("Memory mapping failed: addr={addr:#x}, size={size}: {reason}")]
    MemoryMappingFailed { addr: u64, size: u64, reason: String },
    
    #[error("Register access failed: {register}: {reason}")]
    RegisterAccessFailed { register: String, reason: String },
}
```

### HVF Implementation Layer (hvf/vm.rs & hvf/vcpu.rs)
```rust
// Using the high-level `hv` crate API

/// VM implementation using hv::Vm
pub struct HvfVm {
    vm: Arc<hv::Vm>,
    next_vcpu_id: AtomicU32,
}

impl HvfVm {
    pub fn new() -> Result<Self, HypervisorError> {
        let vm = hv::Vm::new(std::ptr::null_mut())
            .map_err(|e| HypervisorError::VmCreationFailed {
                details: format!("hv::Vm::new failed: {:?}", e),
                os_error: None,
            })?;
        
        Ok(Self {
            vm: Arc::new(vm),
            next_vcpu_id: AtomicU32::new(0),
        })
    }
    
    pub fn map_memory(&self, gpa: u64, host_addr: u64, size: u64, flags: hv::Memory) -> Result<(), HypervisorError> {
        self.vm.map(host_addr, gpa, size, flags)
            .map_err(|e| HypervisorError::MemoryMappingFailed {
                addr: gpa,
                size,
                reason: format!("hv::Vm::map failed: {:?}", e),
            })
    }
    
    pub fn create_vcpu(&self) -> Result<HvfVcpu, HypervisorError> {
        let vcpu_id = self.next_vcpu_id.fetch_add(1, Ordering::SeqCst);
        let vcpu = self.vm.create_cpu()
            .map_err(|e| HypervisorError::VcpuError {
                operation: "create".to_string(),
                details: format!("hv::Vm::create_cpu failed: {:?}", e),
            })?;
        
        Ok(HvfVcpu {
            vcpu: Arc::new(vcpu),
            id: VcpuId(vcpu_id),
        })
    }
}

/// vCPU implementation using hv::Cpu
pub struct HvfVcpu {
    vcpu: Arc<hv::Cpu>,
    id: VcpuId,
}

impl HvfVcpu {
    pub fn run(&self) -> Result<VmExit, HypervisorError> {
        self.vcpu.run()
            .map_err(|e| HypervisorError::VcpuError {
                operation: "run".to_string(),
                details: format!("hv::Cpu::run failed: {:?}", e),
            })?;
        
        // Parse exit information
        let exit_info = self.vcpu.exit_info();
        self.parse_exit_info(exit_info)
    }
    
    pub fn set_register(&self, reg: CpuRegister, value: u64) -> Result<(), HypervisorError> {
        let hv_reg = self.convert_register(reg)?;
        self.vcpu.set_reg(hv_reg, value)
            .map_err(|e| HypervisorError::RegisterAccessFailed {
                register: format!("{:?}", reg),
                reason: format!("hv::Cpu::set_reg failed: {:?}", e),
            })
    }
    
    fn convert_register(&self, reg: CpuRegister) -> Result<hv::Reg, HypervisorError> {
        match reg {
            CpuRegister::InstructionPointer => {
                #[cfg(target_arch = "aarch64")]
                { Ok(hv::Reg::PC) }
                #[cfg(target_arch = "x86_64")]
                { Ok(hv::Reg::RIP) }
            }
            CpuRegister::StackPointer => {
                #[cfg(target_arch = "aarch64")]
                { Ok(hv::Reg::SP) }
                #[cfg(target_arch = "x86_64")]
                { Ok(hv::Reg::RSP) }
            }
            CpuRegister::GeneralPurpose(n) => {
                #[cfg(target_arch = "aarch64")]
                {
                    match n {
                        0 => Ok(hv::Reg::X0),
                        1 => Ok(hv::Reg::X1),
                        // ... other registers
                        _ => Err(HypervisorError::RegisterAccessFailed {
                            register: format!("X{}", n),
                            reason: "Invalid register number".to_string(),
                        })
                    }
                }
                #[cfg(target_arch = "x86_64")]
                {
                    match n {
                        0 => Ok(hv::Reg::RAX),
                        1 => Ok(hv::Reg::RBX),
                        // ... other registers
                        _ => Err(HypervisorError::RegisterAccessFailed {
                            register: format!("R{}", n),
                            reason: "Invalid register number".to_string(),
                        })
                    }
                }
            }
        }
    }
}
```

### VM Exit Integration (hvf/vcpu.rs)
```rust
impl VirtualCpu for HvfVcpu {
    fn run(&self) -> Result<VmExit, HypervisorError> {
        // Run vCPU using hv crate
        self.vcpu.run()
            .map_err(|e| HypervisorError::VcpuError {
                operation: "run".to_string(),
                details: format!("hv::Cpu::run failed: {:?}", e),
            })?;
        
        // Get exit information and convert to standardized VmExit
        let exit_info = self.vcpu.exit_info();
        
        // Use vm_exit_handler! macro for clean exit dispatch
        vm_exit_handler!(exit_info, {
            hv::ExitReason::MemoryFault => self.handle_memory_exit(exit_info),
            hv::ExitReason::Interrupt => self.handle_interrupt_exit(exit_info),
            hv::ExitReason::Hlt => Ok(VmExit::Halt),
            hv::ExitReason::Shutdown => Ok(VmExit::Shutdown),
        })
    }
    
    fn handle_memory_exit(&self, exit_info: &hv::ExitInfo) -> Result<VmExit, HypervisorError> {
        Ok(VmExit::MemoryAccess {
            gpa: GuestAddress(exit_info.memory_fault_gpa()),
            is_write: exit_info.memory_fault_is_write(),
            data_size: exit_info.memory_fault_size(),
            data: exit_info.memory_fault_data(),
        })
    }
}
```

### Backend Selection (backend.rs)
```rust
use cfg_if::cfg_if;

cfg_if! {
    if #[cfg(feature = "hvf")] {
        pub type DefaultHypervisor = hvf::HvfHypervisor;
        pub type DefaultVm = hvf::HvfVm;
        pub type DefaultVcpu = hvf::HvfVcpu;
    } else if #[cfg(feature = "kvm")] {
        pub type DefaultHypervisor = kvm::KvmHypervisor;
        pub type DefaultVm = kvm::KvmVm;
        pub type DefaultVcpu = kvm::KvmVcpu;
    } else {
        compile_error!("No hypervisor backend selected. Enable 'hvf' or 'kvm' feature.");
    }
}

/// Create hypervisor using compile-time backend selection
pub fn create_hypervisor() -> Result<DefaultHypervisor, HypervisorError> {
    // Check hypervisor availability at runtime
    if !DefaultHypervisor::is_available() {
        return Err(HypervisorError::NotAvailable {
            reason: "Hypervisor not supported on this system".to_string(),
        });
    }
    
    DefaultHypervisor::new()
}

/// Runtime capability detection
pub fn check_hypervisor_support() -> bool {
    cfg_if! {
        if #[cfg(feature = "hvf")] {
            hvf::check_hv_support()
        } else if #[cfg(feature = "kvm")] {
            kvm::check_kvm_support()
        } else {
            false
        }
    }
}
```

## Integration Points

### With crab-types
- Import VmExit, VcpuId, GuestAddress from crab-types::traits
- Use vm_exit_handler! macro for exit dispatch
- Implement crab-types::traits::{Hypervisor, VirtualMachine, VirtualCpu}
- Use thiserror for automatic error conversion to CrabError

### With crab-mem
- Accept GuestMemory trait objects for memory operations
- Validate memory ranges before mapping operations
- Use guest_ptr! macros for safe memory access
- Coordinate with memory allocation for MAP_JIT requirements

### Apple-Specific Integration Requirements
- **Entitlements**: Verify com.apple.security.hypervisor entitlement at runtime
- **Memory Allocation**: Coordinate with libc mmap for MAP_JIT memory
- **Thread Management**: Ensure each vCPU runs on dedicated thread
- **Signal Handling**: Handle SIGBUS/SIGSEGV for guest memory faults
- **Resource Cleanup**: Proper cleanup on process termination

### Error Handling Strategy
- All FFI calls wrapped in Result<T, HypervisorError>
- Detailed error context including OS error codes
- Automatic conversion to crab-types::CrabError via From trait
- Structured logging for debugging hypervisor issues

## Testing Strategy

### Unit Tests
- Mock HVF calls for testing error conditions
- Property-based testing for register access patterns
- State machine testing for VM lifecycle

### Integration Tests  
- Actual VM creation on macOS with proper entitlements
- Basic vCPU execution with simple guest code
- Memory mapping validation with various sizes/alignments

### Performance Tests
- VM exit handling latency measurement
- Register access performance benchmarks
- Memory mapping overhead analysis

## Success Criteria
- [ ] All crab-types traits implemented with full functionality
- [ ] Zero unsafe code outside of ffi.rs module
- [ ] Comprehensive error handling with detailed context
- [ ] 100% test coverage for public APIs
- [ ] Performance within 5% of direct HVF usage
- [ ] Clean integration with macro system for exit handling
- [ ] Proper entitlement verification and graceful fallback
- [ ] Cross-platform compatibility with feature flags
- [ ] ARM64 and x86_64 register abstraction working correctly
- [ ] Memory alignment requirements satisfied on Apple Silicon
- [ ] Thread safety for concurrent vCPU operations
- [ ] Proper resource cleanup preventing memory leaks

## Implementation Dependencies

### Core Backend Dependencies
- **enum_dispatch**: Zero-cost backend abstraction (v0.3)
  - Provides: Compile-time backend selection with no runtime overhead
  - Usage: `#[enum_dispatch(HypervisorBackend)]` for trait dispatch
- **libc**: Direct FFI calls and memory management operations
- **thiserror**: Automatic error type derivation with context preservation
- **log**: Structured logging for debugging and performance analysis
- **cfg-if**: Multi-platform conditional compilation support

### FFI Implementation Dependencies  
- **Direct Hypervisor.framework bindings**: Raw C API access
  - Provides: `hv_vm_create`, `hv_vcpu_run`, register access functions
  - Requires: Manual safety wrapper implementation
  - Benefits: Maximum performance, direct control over operations
  
### High-Level Implementation Dependencies
- **hv**: High-level Hypervisor Framework bindings (v0.1.2 - fallback if compilation issues resolved)
  - Provides: `hv::Vm`, `hv::Cpu`, `hv::Reg`, `hv::Memory`, `hv::ExitInfo`
  - Error types: `hv::Error` (needs conversion to our HypervisorError)
  - Memory flags: `hv::Memory::READ`, `hv::Memory::WRITE`, `hv::Memory::EXEC`
  - Usage: Performance comparison baseline against direct FFI

### Testing & Validation Dependencies
- **ctest**: Automated FFI binding validation (gnzlbg/ctest)
- **proptest**: Property-based testing for register operations
- **test-case**: Parameterized testing across backends
- **mockall**: Mock testing for error path validation
- **criterion**: Performance benchmarking with regression detection
- **pprof**: Detailed profiling and flamegraph generation

### Alternative Dependencies (Research References)
- **applevisor**: For ARM64-specific optimizations and register handling patterns
- **hypervisor**: Legacy reference for x86_64 implementation patterns  
- **hv-sys**: Low-level bindings (reference for direct FFI implementation)

## Comprehensive Testing Strategy

### 1. Automated FFI Binding Validation with ctest

**Objective**: Ensure hvf/ffi.rs signatures exactly match Apple's Hypervisor.framework C APIs

**Implementation**: 
```
crates/crab-hv-ffi-test/
├── Cargo.toml           # ctest dependency
├── build.rs             # FFI header validation  
└── src/
    ├── lib.rs           # Empty lib for ctest
    └── ffi_validation.rs # Generated compliance tests
```

**build.rs Strategy**:
```rust
extern crate ctest;
fn main() {
    let mut cfg = ctest::TestGenerator::new();
    cfg.header("/Applications/Xcode.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk/System/Library/Frameworks/Hypervisor.framework/Headers/hv.h")
       .include("path/to/Hypervisor.framework/Headers")
       .flag("-target").flag("arm64-apple-macosx11.0")  // Apple Silicon
       .flag("-target").flag("x86_64-apple-macosx11.0"); // Intel
    cfg.generate("src/ffi.rs", "all.rs");
}
```

**Validation**: Any mismatched constant, struct, or function signature will fail compilation

### 2. Dual Implementation Testing (FFI vs hv crate)

**Objective**: Side-by-side validation of both raw FFI and safe wrapper implementations

**Parameterized Testing with test-case**:
```rust
use test_case::test_case;

#[test_case("ffi")]
#[test_case("safe")]
fn test_create_and_destroy_vm(backend: &str) {
    match backend {
        "ffi" => { 
            let vm = ffi_raw::create_vm().unwrap(); 
            ffi_raw::destroy_vm(vm).unwrap(); 
        }
        "safe" => { 
            let vm = hv::Vm::new().unwrap(); 
            drop(vm); 
        }
        _ => unreachable!(),
    }
}
```

**Coverage Areas**:
- VM creation and destruction lifecycle
- vCPU creation and register access
- Memory mapping operations with alignment validation
- VM exit handling and information retrieval
- Error path verification and propagation

### 3. Property-Based Testing with proptest

**Objective**: Verify register access operations round-trip correctly across all valid inputs

**Register Round-Trip Testing**:
```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn register_roundtrip(reg_val in any::<u8>(), data in any::<u64>()) {
        let vcpu = setup_test_vcpu();
        // FFI path
        ffi_raw::set_register(&vcpu, reg_val.into(), data).unwrap();
        let ffi_read = unsafe { ffi_raw::get_register(&vcpu, reg_val.into()) }.unwrap();
        // Safe wrapper path  
        let safe_read = unsafe { hv::Vcpu::from_raw(vcpu).get_reg(reg_val.into()) }.unwrap();
        prop_assert_eq!(ffi_read, data);
        prop_assert_eq!(safe_read, data);
        prop_assert_eq!(ffi_read, safe_read);
    }
}
```

**Apple Silicon Specific Testing**:
- 16KB memory alignment validation
- MAP_JIT flag requirements
- aarch64 system register access patterns

### 4. Mock Testing for Error Paths with mockall

**Objective**: Test error propagation and handling without real hypervisor dependency

**Mock Implementation**:
```rust
use mockall::predicate::*;
mock! {
    Ffi {}
    trait FfiApi {
        fn create_vm() -> Result<VmHandle, HypervisorError>;
        fn create_vcpu(&self, vm: VmHandle) -> Result<VcpuHandle, HypervisorError>;
        fn run_vcpu(&self, vcpu: VcpuHandle) -> Result<VmExit, HypervisorError>;
    }
}

#[test]
fn test_vm_create_error() {
    let mut mock = MockFfi::new();
    mock.expect_create_vm()
        .return_once(|| Err(HypervisorError::VmCreationFailed { .. }));
    // Verify error propagation through safe wrappers
}
```

**Error Path Coverage**:
- VM creation failures (insufficient privileges, resource exhaustion)
- vCPU creation failures (invalid configuration, limit exceeded)
- Register access failures (invalid register ID, access denied)
- Memory mapping failures (alignment, permissions, address conflicts)

### 5. Integration Testing with Entitlements

**Objective**: Validate real hypervisor operations on properly entitled macOS systems

**Entitlement-Gated Testing**:
```rust
#[test]
#[ignore] // Only run on properly-signed macOS host
fn real_vm_boot() {
    // Capability verification
    assert!(std::process::Command::new("sysctl")
        .arg("kern.hv_support")
        .status().unwrap().success());
    
    // End-to-end VM boot sequence
    let vm = hv::Vm::new().unwrap();
    vm.map_memory(GuestAddress(0x1000), host_ptr, 4096).unwrap();
    let vcpu = vm.create_vcpu(VcpuId(0)).unwrap();
    let exit = vcpu.run().unwrap();
    assert!(matches!(exit, VmExit::MemoryAccess{..}));
}
```

**Known Gotchas Testing**:
- hv_vcpu_run hang prevention (ensure exit conditions exist)
- MMIO access triggers proper exits
- Guest memory boundary validation

### 6. Performance Benchmarking with Criterion

**Objective**: Comprehensive performance comparison between FFI and high-level implementations

**Benchmark Structure**:
```
crab-hv/benches/
├── backend_comparison.rs    # Cross-backend performance tests
├── register_access.rs       # Register operation benchmarks  
├── memory_mapping.rs        # Memory operation benchmarks
└── vm_exit_dispatch.rs      # Exit handling performance
```

**Performance Testing Strategy**:
```rust
use criterion::{criterion_group, criterion_main, Criterion};

fn bench_vm_creation(c: &mut Criterion) {
    let mut group = c.benchmark_group("vm_create");
    for backend in &["ffi", "safe", "mock"] {
        group.bench_function(backend, |b| {
            b.iter(|| {
                let hv = create_hypervisor_with_backend(backend).unwrap();
                let vm = hv.create_vm().unwrap();
                drop(vm);
            })
        });
    }
    group.finish();
}
```

**Performance Targets**:
- FFI implementation within 2% of direct Hypervisor.framework calls
- High-level wrapper overhead <5% compared to FFI implementation
- Zero regressions in CI performance gates

### 7. CI/CD Integration Strategy

**GitHub Actions Workflow**:
```yaml
# .github/workflows/comprehensive-testing.yml
name: Comprehensive Backend Testing

jobs:
  ffi_validation:
    runs-on: macos-latest
    steps:
      - name: Validate FFI bindings
        run: |
          cd crates/crab-hv-ffi-test
          cargo test --release
          
  dual_implementation:
    runs-on: macos-latest  
    steps:
      - name: Test both backends
        run: |
          cargo test --features hvf-ffi
          cargo test --features hvf-safe
          cargo test --features mock
          
  benchmarks:
    runs-on: macos-latest
    steps:
      - name: Performance comparison
        run: |
          cargo bench --features hvf-ffi -- --save-baseline=ffi
          cargo bench --features hvf-safe -- --baseline=ffi
          python scripts/check_performance_regression.py --threshold=0.05
          
  integration:
    runs-on: [self-hosted, macos, entitled]
    steps:
      - name: Real hypervisor tests
        run: |
          cargo test --features hvf-ffi -- --ignored
```

**Quality Gates**:
- 100% FFI binding compliance via ctest validation
- Property-based testing passes for all register operations  
- Integration tests pass on properly entitled macOS runners
- Performance benchmarks within acceptable thresholds
- Mock testing covers all error propagation paths

## Testing Requirements
- **macOS 11.0+**: Minimum OS version for Hypervisor.framework
- **Entitlements**: `com.apple.security.hypervisor` for integration tests
- **Self-Hosted Runner**: macOS system with proper code signing for real hypervisor access
- **Cross-Platform**: Linux support for KVM backend testing (future)
- **CI Infrastructure**: Automated testing, benchmarking, and regression detection
- **Hypervisor Entitlement**: Required for integration tests
- **Admin Privileges**: May be required for some memory operations
- **Hardware Support**: Intel VT-x or Apple Silicon required