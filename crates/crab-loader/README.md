# CrabVMM Linux Kernel Loader (crab-loader)

![status-experimental](https://img.shields.io/badge/status-experimental-orange)

**⚠️ Crab-VMM is pre-alpha research code.** It is *not* hardened, audited, or supported for any production workload. Expect breaking changes and security gaps. Use only in disposable test environments.

`crab-loader` provides functionality to load Linux kernel and initrd images into guest memory, parse ELF, and setup boot parameters.

## Adding to your project

```toml
[dependencies]
crab-loader = { path = "crates/crab-loader", version = "0.0.5-alpha" }
```

## Quick Start

```rust
use crab_loader::load_linux_kernel;

let entry = load_linux_kernel(&guest_mem, Path::new("vmlinuz"))?;
```

## Documentation

See loader details in [docs/architecture.md](../../docs/architecture.md) and error handling in [docs/security.md](../../docs/security.md). 