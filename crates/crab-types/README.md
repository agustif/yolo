# CrabVMM Core Types

![status-experimental](https://img.shields.io/badge/status-experimental-orange)

**⚠️ Crab-VMM is pre-alpha research code.** It is *not* hardened, audited, or supported for any production workload. Expect breaking changes and security gaps. Use only in disposable test environments.

The `crab-types` crate defines core types and trait definitions used across all Crab-VMM components.

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
crab-types = { path = "../crab-types" }
```

## Usage

```rust
use crab_types::{CrabError, CrabResult, VmId};

// Example: parsing a VM Id
let vm_id: VmId = "vm_123".parse()?;
```

## Documentation

- docs/architecture.md — Architecture overview
- docs/security.md — Security strategies

## Testing

Run tests:

```bash
cargo test -p crab-types
``` 