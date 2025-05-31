# Crab-VMM Development Tasks

This document outlines the major tasks for building the Crab-VMM micro-VM monitor based on the provided architecture and recipe.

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

## Immediate Next Steps (High Priority)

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

### `crab-devices` (HIGH PRIORITY - MACRO-ENABLED)

- [x] Define a public `Device` trait with methods like `id`, `activate`, and `reset`.
- [ ] Implement device models using `virtio_device!` macro for consistency.
- [ ] Implement `virtio-blk` device (`crab-devices/virtio/blk`):
    - [ ] Use `virtio_device!` macro for boilerplate reduction.
    - [ ] Handle block device requests with `virtqueue_match!`.
    - [ ] Integrate zero-copy I/O with guest memory macros.
- [ ] Implement `virtio-net` device (`crab-devices/virtio/net`):
    - [ ] Use `virtio_device!` macro for standardized setup.
    - [ ] Tunnel packets through `vmnet.framework`.
    - [ ] Handle networking entitlements.
- [ ] Implement `virtio-rng` and `fwcfg` devices using macro system.
- [ ] Use feature flags to gate device compilation.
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

### `crab-runtime` (HIGH PRIORITY)

- [ ] Integrate components using trait interfaces and new macro system.
- [ ] Use `vm_exit_handler!` for clean exit dispatch in vCPU loops.
- [ ] Implement VM lifecycle orchestration with `profile_span!` for performance tracking.
- [ ] Add `hypercall_dispatch!` integration for guest-host communication.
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

## Advanced Crates & Tooling

### `crab-fuzz` (HIGH PRIORITY - SAFETY)
- [ ] Create fuzz targets for MMIO handlers using `cargo-fuzz`.
- [ ] Add sanitizer wrappers (AddressSanitizer, ThreadSanitizer).
- [ ] Fuzz virtqueue descriptor parsing and guest memory access.
- [ ] Integrate with CI for continuous fuzzing.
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

## Testing & Benchmarking

- [ ] Write unit tests using macro system for reduced boilerplate.
- [ ] Add criterion benchmarks in crab-bench crate.
- [ ] Implement integration tests with macro-generated test helpers.
- [ ] Create fuzz targets in crab-fuzz for all parsing logic.
- [ ] Property tests for memory calculations and device state machines.
- [ ] Add end-to-end tests for VM lifecycle and guest execution.
- [ ] Validate device interactions with integration tests.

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