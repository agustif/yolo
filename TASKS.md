# Crab-VMM Development Tasks

This document outlines the major tasks for building the Crab-VMM micro-VM monitor based on the provided architecture and recipe.

## 🎯 Production Readiness Assessment

### Current Status: ~35% Complete
Crab-VMM is in a **strong intermediate state** with excellent foundations but critical gaps preventing immediate production use.

#### ✅ What's Production-Ready
- **Architecture**: Excellent modular design that rivals Firecracker's structure
- **Platform Integration**: Solid macOS/HVF integration with working guest execution
- **Safety Foundation**: Good Rust practices, error handling, trait abstractions
- **Core Components**: VM lifecycle, memory management, basic device emulation

#### 🚨 Critical Blockers (2-4 weeks to fix)
1. **Compilation Issues**: Multiple crates don't build
2. **Missing Integration**: Runtime components aren't wired together
3. **No Guest OS**: No Linux kernel or userspace to actually run workloads
4. **Resource Limits**: No memory/CPU throttling or limits

#### ⚠️ Production Gaps (2-3 months to close)
1. **Security**: No sandboxing, privilege dropping, or resource isolation
2. **Performance**: No boot optimization, I/O tuning, or benchmarking
3. **Monitoring**: Limited metrics and observability
4. **Testing**: Minimal integration tests for real workloads

### 🚀 Performance vs Containers Potential

#### Performance Advantage: HIGH
```
Container overhead:     ~2-5% CPU, ~50-100MB RAM baseline
Your VMM potential:     ~0.5-2% CPU, ~20-30MB RAM baseline
Boot time target:       <100ms (vs containers ~500ms-2s)
```

#### Safety Advantage: VERY HIGH
```
Containers:     Process isolation (bypassable)
Your VMM:       Hardware isolation (CPU enforced)
```

### 📅 Realistic Production Timeline
## Success Metrics & Validation Criteria

### Phase A: Working MVP (3-4 weeks) - CURRENT FOCUS
- [ ] **Week 1 Success Criteria**:
    - [ ] `cargo check --workspace` passes without errors
    - [ ] All modules compile successfully
    - [ ] No unsafe code violations
- [ ] **Week 2 Success Criteria**:
    - [ ] VmHandle::new() executes without panics
    - [ ] Basic VM lifecycle (create/boot/destroy) works
    - [ ] Components are properly wired together
- [ ] **Week 3 Success Criteria**:
    - [ ] Linux kernel boots to console in <5 seconds
    - [ ] Console I/O works bidirectionally
    - [ ] Python interpreter available in guest
- [ ] **Week 4 Success Criteria**:
    - [ ] `vm.execute_python("print('hello')")` returns "hello"
    - [ ] Performance baseline established
    - [ ] Demo video recorded and published

### Phase B: Production Safety (2-3 months)
- [ ] **Security Validation**:
    - [ ] VMs run in proper sandbox isolation
    - [ ] Resource limits enforced and tested
    - [ ] Security audit completed with no critical findings
- [ ] **Reliability Validation**:
    - [ ] 24-hour stability test with multiple VMs
    - [ ] Comprehensive error handling verified
    - [ ] Memory leaks eliminated

### Phase C: Performance Optimization (4-6 months)
- [ ] **Performance Targets**:
    - [ ] Boot time: <100ms (5-20x faster than containers)
    - [ ] Memory overhead: <30MB (2-5x lower than containers)
    - [ ] CPU overhead: <2% (2-3x lower than containers)
- [ ] **Competitive Benchmarking**:
    - [ ] Performance comparison vs Docker published
    - [ ] Head-to-head vs Firecracker on comparable workloads

### Phase D: Enterprise Ready (6-12 months)
- [ ] **Production Deployment**:
    - [ ] Multi-tenancy support with isolation guarantees
    - [ ] Advanced monitoring/observability with Prometheus integration
    - [ ] CI/CD integration with automated testing
    - [ ] Production deployment tools and documentation

---

## Project Setup & Core Structure

- [x] Create Cargo workspace at the project root (`crab-vmm/Cargo.toml`).
- [x] Define workspace members in `Cargo.toml` pointing to `crates/*`.
- [x] Create the `crates/` directory.
- [x] Create individual crate directories within `crates/` for each component:
    - [x] `crab-types`
    - [x] `crab-hv`
    - [x] `crab-mem`
    - [x] `crab-arch/aarch64`
    - [x] `crab-arch/x86_64`
    - [x] `crab-devices/virtio/net`
    - [x] `crab-devices/virtio/blk`
    - [x] `crab-devices/virtio/rng`
    - [x] `crab-devices/fwcfg`
    - [x] `crab-loader`
    - [x] `crab-jail`
    - [x] `crab-runtime`
    - [x] `crab-metrics`
    - [x] `crab-cli`
- [x] Create `Cargo.toml` for each new crate with basic package information.
- [x] Define dependencies for each crate based on the strict layering rule (no upward dependencies).
- [ ] Complete adding remaining dependencies to Cargo.toml files for crab-jail, crab-runtime, crab-metrics, and crab-cli.
- [ ] Implement and enforce dependency checks (e.g., using `cargo deny` and `depguard`).

## Immediate Next Steps (High Priority - Phase A MVP)

### Week 1: Critical Blockers (URGENT - Preventing Compilation)

- [ ] **Fix Missing Binary References (2-4 hours)**:
  - [ ] Remove references to non-existent binaries in `crab-hv/Cargo.toml` lines 7-58
  - [ ] Delete binary entries: debug_hvf, test_pc_register, hello_vm_diagnostic, etc.
  - [ ] Keep only working demos like `clean_hello_vm.rs` if files exist
  - [ ] Test: `cargo check --workspace` should pass

- [ ] **Fix Type System Issues (4-8 hours)**:
  - [ ] Fix extra angle bracket in `crab-runtime/src/vm/handle.rs:24`
  - [ ] Resolve trait object compatibility in VmHandle struct
  - [ ] Create concrete implementations for missing types:
    - [ ] `GuestMemoryImpl` → use `GuestMemoryMmap` 
    - [ ] `ElfKernelLoader` → implement basic kernel loader
  - [ ] Test: Runtime crate should compile

- [ ] **Fix Missing Modules (2-3 hours)**:
  - [x] Add missing `hyper` dependency for metrics server
  - [ ] Create `crab-runtime/src/vm/metrics.rs` file (move from separate metrics.rs)
  - [ ] Fix import paths in demo.rs to match actual module structure
  - [ ] Add missing `async` feature flag for hyper usage
  - [ ] Test: All runtime modules should compile

- [ ] **Eliminate Unsafe Code Violations (3-4 hours)**:
  - [ ] Replace unsafe memory mapping in `vm/handle.rs:64` with safe alternative
  - [ ] Use proper guest memory abstraction instead of raw pointers
  - [ ] Ensure `#![deny(unsafe_code)]` policy is respected throughout
  - [ ] Test: No unsafe code warnings in runtime crate

### Week 2: Component Integration (8-12 hours total)

- [ ] **Wire VmHandle Components (4-6 hours)**:
  - [ ] Fix trait object issues in VmHandle struct definition
  - [ ] Implement proper hypervisor instantiation in VmHandle::new()
  - [ ] Connect guest memory creation with VM memory mapping
  - [ ] Wire vCPU creation and register configuration
  - [ ] Test: VmHandle::new() and VmHandle::boot() should execute without panics

- [ ] **Implement Concrete Types (3-4 hours)**:
  - [ ] Create `ElfKernelLoader` implementation in crab-loader
  - [ ] Implement `GuestMemoryImpl` wrapper around `GuestMemoryMmap`
  - [ ] Add proper trait implementations for memory and loader types
  - [ ] Test: Kernel loading should work with real ELF files

- [ ] **Complete Device Initialization Chain (2-3 hours)**:
  - [ ] Replace device initialization stubs with working implementations
  - [ ] Wire VirtIO-RNG device creation and activation
  - [ ] Add basic console device for guest communication
  - [ ] Test: Device creation should succeed without "not implemented" errors

### Week 3: Guest OS Support (12-16 hours total)

- [ ] **Linux Kernel Integration (6-8 hours)**:
  - [ ] Download and configure minimal Linux kernel for ARM64
  - [ ] Implement proper ELF parsing and loading in crab-loader
  - [ ] Set up kernel command line and boot parameters
  - [ ] Configure initial RAM disk (initrd) support
  - [ ] Test: Linux kernel should boot to console prompt

- [ ] **Console I/O Implementation (3-4 hours)**:
  - [ ] Complete console device MMIO handling
  - [ ] Implement bidirectional console communication
  - [ ] Add guest stdout/stderr capture
  - [ ] Create host-to-guest command injection
  - [ ] Test: Should be able to send commands and receive output

- [ ] **Python Execution Environment (3-4 hours)**:
  - [ ] Create minimal Alpine Linux initrd with Python
  - [ ] Implement Python code injection through console
  - [ ] Add result capture and parsing
  - [ ] Create ExecutionResult formatting
  - [ ] Test: execute_python("print('hello')") should return "hello"

### Week 4: MVP Validation (8-10 hours total)

- [ ] **End-to-End Testing (4-5 hours)**:
  - [ ] Test complete VM lifecycle (create → start → execute → stop)
  - [ ] Validate Python code execution with various scripts
  - [ ] Test error handling and recovery scenarios
  - [ ] Verify memory cleanup and resource management
  - [ ] Test: Full demo should run successfully every time

- [ ] **Performance Baseline (2-3 hours)**:
  - [ ] Measure VM boot time (target: <500ms for MVP)
  - [ ] Measure Python execution overhead vs native
  - [ ] Profile memory usage during operation
  - [ ] Benchmark against Docker container equivalent
  - [ ] Document: Performance comparison report

- [ ] **Documentation and Demo Polish (2-3 hours)**:
  - [ ] Update README with working examples
  - [ ] Create comprehensive demo script
  - [ ] Add troubleshooting guide
  - [ ] Record demo video showing Python execution
  - [ ] Document: MVP completion milestone

- [ ] **Add remaining dependencies to Cargo.toml files**:
  - [ ] Complete dependencies for `crab-jail` (sandbox-exec, privilege dropping)
  - [ ] Complete dependencies for `crab-runtime` (orchestration, lifecycle management)
  - [ ] Complete dependencies for `crab-metrics` (Prometheus, tracing)
  - [ ] Complete dependencies for `crab-cli` (TOML/YAML parsing, configuration)

- [ ] **Refine crab-types crate**:
  - [ ] Add shared data structures and constants required by other crates
  - [ ] Define common error types and result types
  - [ ] Ensure `no_std` compatibility

- [ ] **Integrate migrated components in crab-runtime**:
  - [ ] Define traits in `crab-types` or `crab-hv` for hypervisor abstraction
  - [ ] Orchestrate VM lifecycle using migrated `crab-mem`, `crab-hv`, and `crab-loader`
  - [ ] Wire components together through well-defined interfaces

- [ ] **Complete Runtime Integration (Critical for MVP)**:
  - [ ] Wire together hypervisor, memory, and device components
  - [ ] Fix trait object and type compatibility issues
  - [ ] Implement working VM lifecycle management
  - [ ] Add basic error handling and logging

- [ ] **Add Minimal Guest OS Support**:
  - [ ] Integrate Linux kernel loading capability
  - [ ] Set up basic initrd/rootfs support
  - [ ] Implement console I/O for guest communication
  - [ ] Create minimal Python execution environment

- [ ] **Start device model implementation**:
  - [ ] Begin with basic VirtIO device trait definition
  - [ ] Implement initial `virtio-rng` device (simplest to start with)
  - [ ] Set up device registration and activation framework
  - [ ] Add integration tests for device functionality

## Component Implementation

### `crab-types`

- [ ] Define `no_std` enums, constants, and register definitions used across crates.
- [ ] Add shared data structures (VM configuration, device descriptors, etc.)
- [ ] Define common error types and result types for cross-crate consistency
- [x] Create `src/lib.rs`.
- [x] Migrate kernel loading logic from old crabapple implementation.
- [x] Migrate VM and vCPU creation logic from old crabapple implementation.
- [x] Migrate guest memory creation logic from old crabapple implementation.
- [x] Migrate kernel loading logic from old implementation.
- [x] Migrate VM and vCPU creation logic from old implementation.
- [x] Migrate guest memory creation logic from old implementation.

### `crab-hv` (HIGH PRIORITY)

- [x] Define trait-based interfaces for hypervisor abstraction.
- [ ] Implement safe wrappers over Apple's Hypervisor.framework using new macros.
- [ ] (Optional/Future) Add conditional compilation (`cfg=linux`) for KVM support.
- [ ] Integrate `vm_exit_handler!` macro for clean exit dispatch.
- [x] Create `src/lib.rs`.
- [x] Migrate VM and vCPU creation logic from old crabapple implementation.
- [x] Define hypervisor abstraction traits for cross-platform support.

### `crab-mem` (HIGH PRIORITY)

- [x] Define trait-based interfaces for memory management.
- [ ] Implement guest RAM slots using `vm-memory` and `guest_ptr!` macros.
- [ ] Add support for paging and ballooning.
- [ ] Integrate guest memory safety macros for bounds checking.
- [x] Create `src/lib.rs`.
- [x] Migrate guest memory creation logic from old crabapple implementation.

### `crab-arch`

- [ ] Implement architecture-specific code for aarch64 and x86_64.
- [ ] Reuse definitions from `crab-types`.
- [x] Create `src/lib.rs` in `aarch64` and `x86_64`.

### `crab-devices` (HIGH PRIORITY - Current Status: 60% Complete)

- [x] Define a public `Device` trait with methods like `id`, `activate`, and `reset`.
- [ ] **Complete VirtIO-RNG Device (2-3 hours - MVP Critical)**:
    - [x] MMIO register handling (80% complete)
    - [ ] Fix device activation and interrupt integration
    - [ ] Complete virtqueue processing for actual RNG data
    - [ ] Add proper error handling and state management
    - [ ] Test: RNG device should provide random data to guest
- [ ] **Finish VirtIO-BLK Device (4-6 hours - Post-MVP)**:
    - [x] Basic MMIO handling implemented
    - [ ] Complete virtqueue descriptor processing
    - [ ] Implement file I/O backend with async operations
    - [ ] Add zero-copy I/O optimization
    - [ ] Test: Block device should handle read/write operations
- [ ] **Implement VirtIO-NET Device (6-8 hours - Future)**:
    - [x] Device structure defined
    - [ ] Integrate with macOS vmnet.framework
    - [ ] Handle networking entitlements and permissions
    - [ ] Implement packet routing and NAT
    - [ ] Test: Network device should provide guest connectivity
- [x] Create `src/lib.rs` in each device crate.

### `crab-loader` (HIGH PRIORITY)

- [x] Define trait-based interfaces for kernel loading.
- [ ] Integrate `linux-loader` for PVH direct-kernel boot with error handling macros.
- [ ] Use guest memory macros for safe kernel placement.
- [x] Create `src/lib.rs`.
- [x] Migrate kernel loading logic from old crabapple implementation.

### `crab-jail` (MEDIUM PRIORITY)

- [x] Add remaining dependencies to Cargo.toml.
- [ ] Implement sandbox-exec profile loading.
- [ ] Implement privilege dropping using `setuid` and `posix_spawnattr_setflags`.
- [x] Create `src/lib.rs`.

### `crab-runtime` (HIGH PRIORITY - Current Status: 40% Complete)

- [ ] **Fix Critical Integration Issues (Week 1-2 Priority)**:
    - [x] High-level API design complete with builder pattern
    - [x] VM configuration system comprehensive
    - [ ] Fix trait object compatibility in VmHandle
    - [ ] Eliminate unsafe code violations
    - [ ] Wire hypervisor, memory, and device components properly
    - [ ] Test: VmHandle should instantiate and boot successfully
- [ ] **Complete VM Lifecycle Implementation (Week 2-3)**:
    - [ ] Implement proper guest OS loading and boot
    - [ ] Add console I/O for guest communication
    - [ ] Complete Python execution pipeline
    - [ ] Add graceful shutdown and cleanup
    - [ ] Test: Full lifecycle should work end-to-end
- [ ] **Add Production Features (Post-MVP)**:
    - [ ] Implement VM lifecycle orchestration with metrics
    - [ ] Use `vm_exit_handler!` for clean exit dispatch in vCPU loops
    - [ ] Add `profile_span!` for performance tracking
    - [ ] Implement `hypercall_dispatch!` for guest-host communication
- [x] Create `src/lib.rs`.

### `crab-metrics` (MEDIUM PRIORITY)

- [x] Add remaining dependencies to Cargo.toml.
- [ ] Implement Prometheus textfile exporter with profiling macro integration.
- [ ] Add tracing layer using `profile_span!` and performance macros.
- [x] Create `src/lib.rs`.

### `crab-cli` (HIGH PRIORITY)

- [x] Add remaining dependencies to Cargo.toml.
- [ ] Use `vmm_main!` macro for standardized CLI setup.
- [ ] Parse configuration with proper error handling using thiserror.
- [ ] Integrate with crab-completions for shell completion generation.
- [x] Create `src/main.rs` and migrate CLI parsing logic.
- [x] Remove old implementation files to avoid duplicates.

## Phase B: Production Safety Features (Post-MVP)

### Security & Isolation (Month 1 of Phase B)

- [ ] **`crab-jail` Implementation (1-2 weeks)**:
    - [ ] Implement macOS sandbox profiles for VM isolation
    - [ ] Add privilege dropping with setuid/setgid
    - [ ] Create resource limits enforcement (memory, CPU, file descriptors)
    - [ ] Add process containerization for additional security
    - [ ] Test: VMs should run in isolated sandbox environment

- [ ] **Resource Management (1 week)**:
    - [ ] Implement memory throttling and limits
    - [ ] Add CPU usage monitoring and limits
    - [ ] Create I/O bandwidth throttling
    - [ ] Add disk space quotas and monitoring
    - [ ] Test: Resource limits should be enforced

### Testing & Quality Assurance

- [ ] **`crab-fuzz` Implementation (1 week)**:
    - [ ] Create fuzz targets for MMIO handlers using `cargo-fuzz`
    - [ ] Add sanitizer wrappers (AddressSanitizer, ThreadSanitizer)
    - [ ] Fuzz virtqueue descriptor parsing and guest memory access
    - [ ] Integrate with CI for continuous fuzzing
    - [ ] Dependencies: All device crates, crab-mem

### `crab-bench` (MEDIUM PRIORITY - PERFORMANCE)
- [ ] Boot time benchmarks (VM creation to kernel printk).
- [ ] VM exit dispatch performance tests.
- [ ] Block and network I/O throughput benchmarks.
- [ ] CI performance regression detection.
- [ ] Dependencies: criterion, crab-runtime, crab-hv

### `crab-completions` (LOW PRIORITY - DX)
- [ ] Generate bash/zsh/fish completions from clap structs.
- [ ] Embed completions in binary or generate via CLI flag.
- [ ] Dependencies: clap, crab-cli

### `crab-api` (MEDIUM PRIORITY - CONTROL PLANE)
- [ ] HTTP/JSON API server for VM lifecycle control.
- [ ] REST endpoints: POST /vm/start, GET /vm/status, POST /vm/stop.
- [ ] Optional authentication and TLS support.
- [ ] Dependencies: hyper/tonic, serde_json, crab-runtime

### `crab-snapshot` (MEDIUM PRIORITY - FEATURES)
- [ ] VM state checkpoint to disk (RAM + vCPU registers).
- [ ] Incremental dirty-page tracking for delta snapshots.
- [ ] Fast restore capability for cloning/scaling.
- [ ] Dependencies: crab-mem, crab-hv, serde

### `crab-plugin` (LOW PRIORITY - EXTENSIBILITY)
- [ ] Dynamic device plugin system using `device_plugin!` macro.
- [ ] Runtime .so/.dylib loading for new VirtIO devices.
- [ ] Plugin registry and discovery mechanism.
- [ ] Dependencies: libloading, crab-types

### `crab-docs` (LOW PRIORITY - DOCUMENTATION)
- [ ] Mermaid diagram generation for architecture docs.
- [ ] ASCII sequence diagrams for VM lifecycle.
- [ ] Interactive documentation tools.

## Cross-cutting Tooling & Practices

- [x] Configure `tracing` integration with macro system (`profile_span!`).
- [x] Use `thiserror` for automatic error Display/From implementations.
- [ ] Enforce code quality with `cargo clippy --deny warnings` and `rustfmt`.
- [ ] Set up `cargo public-api` in CI to track public API stability.
- [ ] Integrate MIRI for memory safety checks on pure-Rust modules.
- [ ] Set up `mdBook` in `docs/` for building the documentation site.

## Safety & Quality Assurance

- [ ] **Fuzzing Integration**: Use crab-fuzz for continuous security testing.
- [ ] **Sanitizer CI Jobs**: Enable ASan/TSan on device and memory modules.
- [ ] **Miri Verification**: Run critical unsafe code under Miri in nightly.
- [ ] **Coverage Tracking**: Publish code coverage with Codecov integration.

## Testing Strategy (Aligned with Development Phases)

### Phase A MVP Testing (Weeks 1-4)
- [x] Unit tests exist for core components
- [ ] **Integration Testing (Week 4)**:
    - [ ] End-to-end VM lifecycle tests
    - [ ] Python execution validation tests
    - [ ] Device interaction testing
    - [ ] Error handling and recovery tests
    - [ ] Memory cleanup verification

### Phase B Production Testing (Months 1-3)
- [ ] **Comprehensive Test Suite**:
    - [ ] Property tests for memory calculations and device state machines
    - [ ] Criterion benchmarks in crab-bench crate for performance regression detection
    - [ ] Fuzz targets for all MMIO handlers and parsing logic
    - [ ] Load testing with multiple concurrent VMs
    - [ ] Security testing with malicious guest code
- [ ] **Performance Benchmarking**:
    - [ ] Boot time measurements (target: <100ms)
    - [ ] Memory efficiency vs containers
    - [ ] CPU overhead measurements
    - [ ] I/O throughput comparisons

## CI/Release Pipeline

- [ ] **Quality Gates**: clippy + rustfmt enforcement, coverage thresholds.
- [ ] **Performance Gates**: Boot time regression detection via crab-bench.
- [ ] **Multi-platform**: GitHub Actions matrix for macOS ARM64/x64 + Linux.
- [ ] **Universal Binaries**: `cargo zigbuild` for cross-compilation.
- [ ] **Code Signing**: macOS codesigning with hypervisor entitlements.
- [ ] **Notarization**: Apple notarization for security compliance.
- [ ] **Release Automation**: `cargo-release` for version bumps and changelogs.
- [ ] **Distribution**: Homebrew cask for `brew install crab-vmm`.
- [ ] **Integration Testing**: Automate VM lifecycle and device interaction tests in CI.
- [ ] **Fuzzing Integration**: Continuous fuzzing for MMIO handlers and guest memory access.

## Developer Experience

- [ ] **Workspace Dependencies**: Centralized version management.
- [ ] **VSCode Integration**: Commit `.vscode/settings.json` for rust-analyzer.
- [ ] **Shell Completions**: Generate via crab-completions crate.
- [ ] **Documentation**: Interactive diagrams and device development cookbook.