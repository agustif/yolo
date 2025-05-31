# CrabVMM Hypervisor Backends

![status-experimental](https://img.shields.io/badge/status-experimental-orange)

**⚠️ Crab-VMM is pre-alpha research code.** It is *not* hardened, audited, or supported for any production workload. Expect breaking changes and security gaps. Use only in disposable test environments.

The `crab-hv` crate provides the `HypervisorBackend` implementations for Crab-VMM:

- Apple Hypervisor Framework (HVF) on macOS
- KVM on Linux

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
crab-hv = { path = "../crab-hv" }
```

## Features

- `hvf-ffi` (default): Low-level FFI bindings to Hypervisor.framework
- `hvf-safe`: High-level `hv` crate bindings (comparison baseline)
- `kvm`: KVM support via `kvm-ioctls` and `kvm-bindings`

Enable Linux support with:

```toml
[features]
crab-hv = ["kvm"]
```

## Quick Start

```rust
use crab_hv::{HvfHypervisor, KvmHypervisor};

if HvfHypervisor::is_available() {
    let hypervisor = HvfHypervisor::new()?;
    // Create VM, vCPU, etc.
} else if KvmHypervisor::is_available() {
    let hypervisor = KvmHypervisor::new()?;
    // Create VM, vCPU, etc.
}
```

## Documentation

For detailed design and API usage, see:

- docs/architecture.md  — High-level architecture overview
- docs/hypervisor.md    — Hypervisor backend details
- docs/security.md      — Security isolation details 