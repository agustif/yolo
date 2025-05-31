# YOLO CLI Reference

![status-experimental](https://img.shields.io/badge/status-experimental-orange)

**⚠️ Crab-VMM is pre-alpha research code.** It is *not* hardened, audited, or supported for any production workload. Expect breaking changes and security gaps. Use only in disposable test environments.

The `crab-cli` crate provides the `yolo` binary: a single-binary tool for managing Crab-VMM micro-VMs.

## Installation

```bash
cargo install --path crates/crab-cli --bin yolo
```

## Quick Start

```bash
# Launch a VM with a kernel and rootfs
yolo run \
  --kernel ./vmlinuz \
  --rootfs ./rootfs.ext4 \
  --mem 512M --cpus 2 \
  --detach

# List running VMs
yolo list

# Show VM status
yolo status <vm-id>
```

## Examples

A full integration demo is available in:

```
crates/crab-cli/examples/demo_vm_integration.rs
```

You can run it via:

```bash
cargo run --example demo_vm_integration --package crab-cli --features default
```

## Documentation

For comprehensive CLI usage and advanced workflows, see:

- docs/cli.md  — Full command reference
- docs/architecture.md  — High-level architecture overview
- docs/security.md  — Security isolation details
- docs/containers.md  — Container image support
- docs/hypervisor.md  — Hypervisor backends 