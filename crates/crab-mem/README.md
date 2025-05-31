# CrabVMM Memory Management (crab-mem)

![status-experimental](https://img.shields.io/badge/status-experimental-orange)

**⚠️ Crab-VMM is pre-alpha research code.** It is *not* hardened, audited, or supported for any production workload. Expect breaking changes and security gaps. Use only in disposable test environments.

`crab-mem` provides utilities for managing guest memory regions, including safe allocation, guard pages, and memory mapping.

## Adding to your project

```toml
[dependencies]
crab-mem = { path = "crates/crab-mem", version = "0.0.5-alpha" }
```

## Quick Start

```rust
use crab_mem::create_guest_memory;

let guest_mem = create_guest_memory(512 * 1024 * 1024)?; // 512MB
```

## Documentation

See memory isolation and management details in [docs/architecture.md](../../docs/architecture.md). 