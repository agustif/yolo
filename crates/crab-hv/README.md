# CrabVMM Hypervisor Abstraction (crab-hv)

![status-experimental](https://img.shields.io/badge/status-experimental-orange)

**⚠️ Crab-VMM is pre-alpha research code.** It is *not* hardened, audited, or supported for any production workload. Expect breaking changes and security gaps. Use only in disposable test environments.

`crab-hv` provides the `HypervisorBackend` trait and implementations for Apple Hypervisor Framework (HVF) and KVM on Linux.

## Adding to your project

```toml
[dependencies]
crab-hv = { path = "crates/crab-hv", version = "0.0.5-alpha" }
```

Enable a backend via features:

```toml
[features]
hvf = []     # Apple Hypervisor Framework
kvm = []     # KVM on Linux
```

## Quick Start

```rust
use crab_hv::hvf::HvfHypervisor;

if HvfHypervisor::is_available() {
    let hv = HvfHypervisor::new().unwrap();
    // create VM via hv.create_vm()...
}
```

## Documentation

See the Hypervisor reference in [docs/hypervisor.md](../../docs/hypervisor.md). 