# CrabVMM Runtime Library

![status-experimental](https://img.shields.io/badge/status-experimental-orange)

**⚠️ Crab-VMM is pre-alpha research code.** It is *not* hardened, audited, or supported for any production workload. Expect breaking changes and security gaps. Use only in disposable test environments.

The `crab-runtime` crate provides the core runtime API for creating, configuring, and managing micro-VMs in Rust.

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
crab-runtime = { path = "../crab-runtime" }
```

## Quick Start

```rust
use crab_runtime::{VirtualMachine, MB};

// Build a VM with 512 MiB RAM and 2 vCPUs
display(vm.configuration());
let vm = VirtualMachine::builder()
    .memory(512 * MB)
    .vcpus(2)
    .build()?;

// Execute a command in the VM
let result = vm.execute_command("echo hello")?;
assert_eq!(result.stdout, "hello\n");
```

## Examples

Examples demonstrating `crab-runtime` can be found in the top-level `examples/` directory:

```
examples/high_level_demo.rs
examples/clean_hello_vm.rs
```

Run them with:

```bash
cargo run --example high_level_demo
cargo run --example clean_hello_vm
```

## Documentation

See the shared documentation under the project `docs/`:

- docs/architecture.md    — System architecture overview
- docs/security.md        — Security isolation details
- docs/cli.md             — CLI command reference
- docs/hypervisor.md      — Hypervisor backend specifics
- docs/containers.md      — Container image support
