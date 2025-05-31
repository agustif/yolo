# crab-runtime v0.0.5-alpha

![status-experimental](https://img.shields.io/badge/status-experimental-orange)

**⚠️ This crate is experimental.** 🚧 Experimental micro-VMM – do NOT use in production.

High-level runtime library for creating and managing Crab-VMM micro-VMs.

## Quickstart

Add to your `Cargo.toml`:
```toml
[dependencies]
crab-runtime = { path = "../crab-runtime" }
```

Use in code:
```rust
use crab_runtime::{VirtualMachine, MB};

let vm = VirtualMachine::builder()
    .memory(512 * MB)
    .vcpus(2)
    .build()?;
```

For architecture overview, see [docs/architecture.md](../docs/architecture.md).

## Usage

// TODO: Add usage examples for crab-runtime

## Documentation

Refer to the [project docs](../../docs/README.md) for architecture and usage details.
