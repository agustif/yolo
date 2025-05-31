# CrabVMM Filesystem Jail (crab-jail)

![status-experimental](https://img.shields.io/badge/status-experimental-orange)

**⚠️ Crab-VMM is pre-alpha research code.** It is *not* hardened, audited, or supported for any production workload. Expect breaking changes and security gaps. Use only in disposable test environments.

`crab-jail` manages filesystem jails for VM isolation, setting up chroot environments with minimal files and device mount points.

## Adding to your project

```toml
[dependencies]
crab-jail = { path = "crates/crab-jail", version = "0.0.5-alpha" }
```

## Quick Start

```rust
use crab_jail::setup_chroot_jail;

setup_chroot_jail(vm_id, &jail_path)?;
```

## Documentation

See filesystem isolation details in [docs/architecture.md](../../docs/architecture.md) and [docs/security.md](../../docs/security.md). 