# YOLO CLI Reference

![status-experimental](https://img.shields.io/badge/status-experimental-orange)

**⚠️ Crab-VMM is pre-alpha research code.** It is *not* hardened, audited, or supported for any production workload. Expect breaking changes and security gaps. Use only in disposable test environments.

**You Only Load Once** - A comprehensive micro-VM manager for macOS and Linux

## Overview

YOLO is a single-binary CLI tool that provides complete control over micro-VM lifecycle, configuration, and observability. Built on the Crab-VMM foundation, it offers container-like simplicity with VM-level security isolation.

## Installation

```bash
# Install from source
cargo install --path crates/crab-cli --bin yolo

# Or use pre-built binaries
curl -L https://github.com/your-org/crab-vmm/releases/latest/download/yolo-macos -o yolo
chmod +x yolo && sudo mv yolo /usr/local/bin/
```

## Quick Start

```bash
# Launch a VM immediately
yolo run \
  --kernel ./vmlinuz \
  --rootfs ./rootfs.ext4 \
  --mem 512M --cpus 2 \
  --device virtio-net

# Launch from container image
yolo run --image alpine:latest --mem 256M --cpus 1

# List running VMs
yolo list

# Get VM status
yolo status <vm-id>
```

---

## 1. VM Lifecycle Commands

### 1.1 `yolo run`

**Purpose**: Create a new micro-VM, configure it, and immediately launch it.

**Usage**:
```bash
yolo run [OPTIONS]
```

**Options**:
- `--kernel <path>`: Path to Linux kernel image (ELF or ARM Image)
- `--initrd <path>`: Path to initrd or initramfs (optional)
- `--rootfs <path>`: Root filesystem image (ext4, squashfs, etc.)
- `--image <ref>`: Container image reference (e.g., `alpine:latest`)
- `--mem <size>`: Guest memory size (`512M`, `1G`, `2G`)
- `--cpus <n>`: Number of vCPUs (default: 1)
- `--cmdline "<args>"`: Kernel command-line string
- `--device <spec>`: Device specification (repeatable)
- `--snapshot <name>`: Start from named snapshot
- `--headless`: Run without console attachment
- `--detach`: Launch in background and return VM ID
- `--name <vm-name>`: Human-friendly VM name

**Examples**:

```bash
# Traditional kernel/rootfs boot
yolo run \
  --kernel ./vmlinuz \
  --initrd ./initrd.img \
  --rootfs ./root.ext4 \
  --mem 512M --cpus 2 \
  --cmdline "console=ttyS0 root=/dev/vda1 rw" \
  --device virtio-net \
  --detach

# Container image boot
yolo run \
  --image ubuntu:22.04 \
  --mem 1G --cpus 2 \
  --name web-server \
  --detach

# From snapshot
yolo run \
  --snapshot production-baseline \
  --mem 2G --cpus 4 \
  --name restored-vm
```

**Output**:
```bash
VM launched: id=0x17f2d3, name=web-server
```

### 1.2 `yolo start`

**Purpose**: Resume a VM that was previously created but not started, or restart a stopped VM.

**Usage**:
```bash
yolo start <vm-id>
```

**Examples**:
```bash
yolo start 0x17f2d3
yolo start web-server  # Using name instead of ID
```

**Output**:
```bash
VM 0x17f2d3 started.
```

### 1.3 `yolo stop`

**Purpose**: Gracefully shut down a running VM.

**Usage**:
```bash
yolo stop [OPTIONS] <vm-id>
```

**Options**:
- `--timeout <seconds>`: Maximum time to wait for graceful shutdown (default: 30)
- `--force`: Force stop if graceful shutdown fails

**Examples**:
```bash
yolo stop 0x17f2d3
yolo stop --timeout 60 web-server
yolo stop --force 0x17f2d3
```

**Output**:
```bash
VM 0x17f2d3 stopping...
VM 0x17f2d3 stopped.
```

### 1.4 `yolo kill`

**Purpose**: Immediately terminate a VM process (SIGKILL equivalent).

**Usage**:
```bash
yolo kill <vm-id>
```

**Examples**:
```bash
yolo kill 0x17f2d3
```

**Output**:
```bash
VM 0x17f2d3 killed.
```

### 1.5 `yolo status`

**Purpose**: Display current state and runtime information for a VM.

**Usage**:
```bash
yolo status [OPTIONS] <vm-id>
```

**Options**:
- `--format <json|table>`: Output format (default: table)

**Examples**:
```bash
yolo status 0x17f2d3
yolo status --format json web-server
```

**Output**:
```bash
VM 0x17f2d3: running (uptime: 14s, vcpus:2, mem:512M)
  Guest Memory: 512M allocated, 245M used
  vCPUs: 2 active, 1.2% avg utilization
  Devices: virtio-blk (rootfs), virtio-net (NAT)
  Network: 192.168.64.2, MAC: 02:00:00:00:00:01
```

---

## 2. Configuration & Resource Management

### 2.1 `yolo create`

**Purpose**: Define a VM configuration without immediately launching it.

**Usage**:
```bash
yolo create [OPTIONS]
```

**Options**: Same as `yolo run`, plus:
- `--id <uuid>`: Override default generated VM ID
- `--config <path>`: Path to JSON/YAML configuration file

**Examples**:
```bash
# Create from CLI flags
yolo create \
  --id f6b2fa \
  --name "test-vm" \
  --kernel ./vmlinuz \
  --rootfs ./root.ext4 \
  --mem 1G --cpus 4 \
  --device virtio-net \
  --cmdline "console=ttyS0"

# Create from config file
yolo create --config vm-spec.json
```

**Config File Example** (`vm-spec.json`):
```json
{
  "id": "f6b2fa",
  "name": "analytics-vm", 
  "kernel": "/path/to/vmlinuz",
  "rootfs": "/path/to/rootfs.ext4",
  "mem": "1G",
  "cpus": 4,
  "devices": [
    {"type": "virtio-net", "mac": null},
    {"type": "virtio-blk", "path": "/data.img", "readonly": false}
  ],
  "cmdline": "console=ttyAMA0 root=/dev/vda1 rw"
}
```

### 2.2 `yolo config`

**Purpose**: Display or modify VM configuration.

**Usage**:
```bash
yolo config <vm-id>
yolo config <vm-id> --set <key>=<value>
```

**Examples**:
```bash
# View configuration
yolo config f6b2fa

# Modify configuration (VM must be stopped)
yolo config f6b2fa --set cpus=8
yolo config f6b2fa --set mem=2G
```

### 2.3 `yolo list`

**Purpose**: List all known VMs with their current states.

**Usage**:
```bash
yolo list [OPTIONS]
```

**Options**:
- `--format <json|table>`: Output format (default: table)
- `--filter <state>`: Filter by state (running, stopped, paused, error)

**Examples**:
```bash
yolo list
yolo list --filter running
yolo list --format json
```

**Output**:
```bash
ID       Name       State     Mem   vCPUs   Uptime
0x17f2d3 test-vm    running   512M  2       00:00:14
f6b2fa   analytics  stopped   1G    4       -
a1b2c3   web-app    running   256M  1       00:05:32
```

### 2.4 `yolo list-resources`

**Purpose**: Show detailed host resource allocation for a VM.

**Usage**:
```bash
yolo list-resources <vm-id>
```

**Examples**:
```bash
yolo list-resources f6b2fa
```

**Output**:
```bash
VM f6b2fa resources:
  Guest Mem: 0x1000_0000-0x3000_0000 (512M)
  Host Mem: 1.2G allocated, 512M mapped
  vCPUs: threads 12,13 (cores 2,3)
  vmnet: en5 (NAT mode)
  Block Device: /path/to/root.ext4 (cache=none)
  PID: 1234 (sandbox: enabled)
```

---

## 3. Device Management

### 3.1 `yolo add-device`

**Purpose**: Dynamically attach a device to a VM.

**Usage**:
```bash
yolo add-device <vm-id> <device-spec>
```

**Device Specifications**:
- `virtio-blk,path=<file>,readonly=<true|false>`
- `virtio-net,mac=<address>,bridge=<name>`
- `virtio-rng`
- `virtio-console,path=<socket>`

**Examples**:
```bash
yolo add-device f6b2fa virtio-blk,path=/data.img,readonly=false
yolo add-device f6b2fa virtio-net,mac=02:00:00:12:34:56
yolo add-device f6b2fa virtio-rng
```

### 3.2 `yolo remove-device`

**Purpose**: Detach a device from a VM.

**Usage**:
```bash
yolo remove-device <vm-id> <device-id>
```

**Examples**:
```bash
yolo remove-device f6b2fa 1
```

### 3.3 `yolo list-devices`

**Purpose**: Show all devices attached to a VM.

**Usage**:
```bash
yolo list-devices <vm-id>
```

**Examples**:
```bash
yolo list-devices f6b2fa
```

**Output**:
```bash
VM f6b2fa devices:
  [0] virtio-blk: /root.ext4 (rw)
  [1] virtio-blk: /data.img (rw) 
  [2] virtio-net: NAT (MAC: 02:00:00:00:00:01)
  [3] virtio-rng: entropy
```

---

## 4. Snapshots & Restore

### 4.1 `yolo snapshot`

**Purpose**: Take a point-in-time checkpoint of a VM's memory and CPU state.

**Usage**:
```bash
yolo snapshot <vm-id> --name <snapshot-name> [OPTIONS]
```

**Options**:
- `--compress`: Compress snapshot data (slower save, faster load)
- `--include-devices`: Include device state in snapshot
- `--path <directory>`: Custom snapshot storage path

**Examples**:
```bash
yolo snapshot 0x17f2d3 --name before-upgrade
yolo snapshot web-server --name clean-boot --compress
```

**Output**:
```bash
Snapshot saved: before-upgrade
  Size: 245MB (compressed: 89MB)
  Path: ~/.yolo/snapshots/0x17f2d3-before-upgrade.img
  Devices: 3 included
  Time: 2.3s
```

### 4.2 `yolo restore`

**Purpose**: Restore a VM from a snapshot.

**Usage**:
```bash
yolo restore <vm-id> --snapshot <snapshot-name> [OPTIONS]
```

**Options**:
- `--new-id`: Create new VM instead of replacing existing
- `--verify`: Verify snapshot integrity before restore

**Examples**:
```bash
yolo restore 0x17f2d3 --snapshot before-upgrade
yolo restore --new-id analytics-restored --snapshot clean-boot
```

**Output**:
```bash
VM 0x17f2d3 restored to snapshot 'before-upgrade' (state: stopped)
Use 'yolo start 0x17f2d3' to resume execution.
```

### 4.3 `yolo list-snapshots`

**Purpose**: List available snapshots.

**Usage**:
```bash
yolo list-snapshots [vm-id]
```

**Examples**:
```bash
yolo list-snapshots
yolo list-snapshots 0x17f2d3
```

---

## 5. Observability: Metrics & Logs

### 5.1 `yolo metrics`

**Purpose**: Display runtime performance counters and statistics.

**Usage**:
```bash
yolo metrics <vm-id> [OPTIONS]
```

**Options**:
- `--format <json|prom|plain>`: Output format (default: plain)
- `--watch`: Continuously update metrics
- `--interval <seconds>`: Update interval for watch mode

**Examples**:
```bash
yolo metrics 0x17f2d3
yolo metrics 0x17f2d3 --format json
yolo metrics 0x17f2d3 --watch --interval 5
```

**Output**:
```bash
VM 0x17f2d3 metrics (last 60s):
  CPU Usage: 12.5% (avg), 45.2% (peak)
  Memory: 245M/512M used (47.8%)
  VM Exits: 750/sec (avg), 1,240/sec (peak)
  Disk I/O: 1,240 reads, 560 writes (3.2MB/s)
  Network: 13,000 rx packets, 12,840 tx packets
  Boot Time: 0.8s
  Uptime: 00:14:32
```

**JSON Format**:
```json
{
  "vm_id": "0x17f2d3",
  "timestamp": "2024-01-15T10:30:00Z",
  "cpu_usage_pct": 12.5,
  "memory_used_bytes": 256901120,
  "memory_total_bytes": 536870912,
  "exits_per_sec": 750,
  "disk_ops": {
    "read": 1240,
    "write": 560,
    "throughput_bps": 3355443
  },
  "net_pkts": {
    "rx": 13000,
    "tx": 12840
  },
  "uptime_seconds": 872
}
```

### 5.2 `yolo logs`

**Purpose**: View VMM and guest console logs.

**Usage**:
```bash
yolo logs <vm-id> [OPTIONS]
```

**Options**:
- `--follow`, `-f`: Stream new logs as they arrive
- `--since <time>`: Show logs since time (e.g., `5m`, `1h`, `2024-01-15T10:00:00Z`)
- `--lines <n>`: Number of recent lines to show (default: 100)
- `--level <level>`: Filter by log level (error, warn, info, debug, trace)

**Examples**:
```bash
# View recent logs
yolo logs 0x17f2d3

# Follow logs in real-time
yolo logs 0x17f2d3 --follow

# Show logs from last 5 minutes
yolo logs 0x17f2d3 --since 5m

# Show only errors and warnings
yolo logs 0x17f2d3 --level warn
```

**Output**:
```bash
2024-01-15T10:30:15Z [INFO ] VM 0x17f2d3: vCPU 0 started
2024-01-15T10:30:15Z [INFO ] VM 0x17f2d3: Guest kernel loaded at 0x1000000
2024-01-15T10:30:16Z [DEBUG] VM 0x17f2d3: VM exit reason=HLT, rip=0x1000450
2024-01-15T10:30:17Z [INFO ] VM 0x17f2d3: Guest console: Linux version 6.1.0...
2024-01-15T10:30:18Z [WARN ] VM 0x17f2d3: High VM exit rate: 1240/sec
```

---

## 6. Advanced Operations

### 6.1 `yolo attach-console`

**Purpose**: Connect to a VM's serial console for interactive access.

**Usage**:
```bash
yolo attach-console <vm-id>
```

**Examples**:
```bash
yolo attach-console 0x17f2d3
```

**Controls**:
- `Ctrl+]`: Detach from console (VM continues running)
- `Ctrl+C`: Send interrupt to guest

**Output**:
```bash
Attaching to VM 0x17f2d3 console... (Ctrl+] to detach)

Welcome to Alpine Linux 3.18
alpine-vm login: _
```

### 6.2 `yolo detach-console`

**Purpose**: Detach from a VM's console (alternative to Ctrl+]).

**Usage**:
```bash
yolo detach-console <vm-id>
```

### 6.3 `yolo exec`

**Purpose**: Execute a command inside a running VM.

> **Note**: Requires guest agent support (future implementation)

**Usage**:
```bash
yolo exec <vm-id> [OPTIONS] -- <command> [args...]
```

**Options**:
- `--user <username>`: Run as specific user
- `--workdir <path>`: Set working directory
- `--env <key=value>`: Set environment variable

**Examples**:
```bash
yolo exec 0x17f2d3 -- ls -la /
yolo exec 0x17f2d3 --user root -- cat /proc/meminfo
yolo exec 0x17f2d3 --workdir /tmp -- pwd
```

### 6.4 `yolo network-info`

**Purpose**: Display network configuration and status for a VM.

**Usage**:
```bash
yolo network-info <vm-id>
```

**Examples**:
```bash
yolo network-info 0x17f2d3
```

**Output**:
```bash
VM 0x17f2d3 network:
  Interface: virtio-net (device 0)
  MAC: 02:00:00:00:00:01
  Guest IP: 192.168.64.2/24
  Gateway: 192.168.64.1
  DNS: 192.168.64.1
  NAT via: en6 (host interface)
  Port Forwards: 
    22 -> 192.168.64.2:22 (SSH)
    80 -> 192.168.64.2:80 (HTTP)
```

---

## 7. Global Options & Configuration

### 7.1 Global Flags

Available for all commands:

- `--config-dir <path>`: Override default config directory (`~/.yolo`)
- `--log-level <level>`: Set logging level (error, warn, info, debug, trace)
- `--json`: Output in JSON format where applicable
- `--quiet`: Suppress non-essential output
- `--verbose`: Enable verbose output

### 7.2 Configuration File

Global configuration file: `~/.yolo/config.toml`

```toml
[general]
default_memory = "512M"
default_cpus = 2
log_level = "info"

[paths]
kernels = "/usr/local/share/yolo/kernels"
images = "~/.yolo/images"
snapshots = "~/.yolo/snapshots"

[hypervisor]
backend = "hvf"  # hvf (macOS) or kvm (Linux)

[network]
default_bridge = "yolo0"
nat_range = "192.168.64.0/24"

[security]
sandbox_enabled = true
seccomp_enabled = true  # Linux only
```

### 7.3 Environment Variables

- `YOLO_CONFIG_DIR`: Override config directory
- `YOLO_LOG_LEVEL`: Set default log level
- `YOLO_HYPERVISOR`: Override hypervisor backend
- `YOLO_NO_SANDBOX`: Disable sandboxing (development only)

---

## 8. Examples & Workflows

### 8.1 Development Workflow

```bash
# Create development VM
yolo create \
  --name dev-env \
  --image ubuntu:22.04 \
  --mem 2G --cpus 4 \
  --device virtio-blk,path=./project.ext4

# Start and attach console
yolo start dev-env
yolo attach-console dev-env

# Take snapshot before experiments
yolo snapshot dev-env --name clean-state

# Later, restore if needed
yolo stop dev-env
yolo restore dev-env --snapshot clean-state
yolo start dev-env
```

### 8.2 Multi-VM Setup

```bash
# Create web tier
yolo run \
  --name web-01 \
  --image nginx:alpine \
  --mem 256M --cpus 1 \
  --detach

# Create app tier  
yolo run \
  --name app-01 \
  --image node:18-alpine \
  --mem 512M --cpus 2 \
  --detach

# Create database tier
yolo run \
  --name db-01 \
  --image postgres:15-alpine \
  --mem 1G --cpus 2 \
  --device virtio-blk,path=./postgres-data.ext4 \
  --detach

# Monitor all VMs
yolo list
yolo metrics web-01 --watch
```

### 8.3 Container Migration

```bash
# Migrate from Docker
docker save myapp:latest | yolo import --name myapp-vm

# Or pull directly
yolo run --image myapp:latest --name migrated-app

# Verify migration
yolo status migrated-app
yolo logs migrated-app --follow
```

---

## 9. Troubleshooting

### 9.1 Common Issues

**VM won't start**:
```bash
# Check VM configuration
yolo config <vm-id>

# Check system resources
yolo list-resources <vm-id>

# View detailed logs
yolo logs <vm-id> --level debug
```

**Performance issues**:
```bash
# Monitor metrics
yolo metrics <vm-id> --watch

# Check for high VM exit rates
yolo logs <vm-id> --level warn
```

**Network connectivity**:
```bash
# Check network configuration
yolo network-info <vm-id>

# Verify host networking
ping 192.168.64.1  # Default gateway
```

### 9.2 Debug Mode

```bash
# Enable verbose logging
export YOLO_LOG_LEVEL=debug
yolo run --verbose <other-options>

# Check hypervisor status
yolo system-info
```

### 9.3 Recovery

```bash
# Force kill unresponsive VM
yolo kill <vm-id>

# Clean up orphaned resources
yolo cleanup

# Reset configuration
rm -rf ~/.yolo/vms/<vm-id>
```

---

## 10. Security Considerations

### 10.1 Sandboxing

YOLO employs multiple isolation layers:

- **Process isolation**: Each VM runs in isolated processes
- **Resource limits**: Memory and CPU bounds via cgroups (Linux)
- **Seccomp filters**: Restricted syscall access (Linux)
- **Sandbox profiles**: Restricted system access (macOS)

### 10.2 Best Practices

1. **Run with minimal privileges**:
   ```bash
   # Don't run as root
   sudo adduser yolo-user
   sudo usermod -a -G kvm yolo-user  # Linux only
   ```

2. **Use read-only images when possible**:
   ```bash
   yolo add-device vm-id virtio-blk,path=data.img,readonly=true
   ```

3. **Regular snapshot backups**:
   ```bash
   yolo snapshot vm-id --name "backup-$(date +%Y%m%d)"
   ```

4. **Monitor resource usage**:
   ```bash
   yolo metrics vm-id --watch
   ```

---

## 11. Integration & APIs

### 11.1 Programmatic Access

```bash
# JSON output for scripting
yolo list --format json | jq '.[] | select(.state == "running")'

# Status monitoring
while true; do
  yolo metrics vm-id --format json >> metrics.log
  sleep 60
done
```

### 11.2 CI/CD Integration

```bash
# GitLab CI example
test:
  script:
    - yolo run --image test-runner:latest --name ci-$CI_JOB_ID --detach
    - yolo exec ci-$CI_JOB_ID -- make test
    - yolo logs ci-$CI_JOB_ID > test.log
  after_script:
    - yolo kill ci-$CI_JOB_ID || true
```

---

## 12. Performance Tuning

### 12.1 Memory Optimization

```bash
# Use appropriate memory sizes
yolo create --mem 256M  # Minimal Alpine
yolo create --mem 512M  # Standard Ubuntu
yolo create --mem 1G    # Development environment
yolo create --mem 2G+   # Heavy workloads
```

### 12.2 CPU Optimization

```bash
# Match workload requirements
yolo create --cpus 1    # Single-threaded apps
yolo create --cpus 2    # Balanced workloads  
yolo create --cpus 4+   # CPU-intensive tasks
```

### 12.3 Storage Optimization

```bash
# Use SquashFS for read-only data
yolo add-device vm-id virtio-blk,path=data.squashfs,readonly=true

# Enable compression for snapshots
yolo snapshot vm-id --name backup --compress
```

---

## 13. Platform-Specific Notes

### 13.1 macOS

- Requires macOS 10.15+ with Hypervisor.framework
- Uses vmnet.framework for networking
- Sandbox profiles apply per-VM security
- No cgroups; uses macOS resource limits

### 13.2 Linux

- Requires KVM support (`/dev/kvm` accessible)
- Uses cgroups v2 for resource isolation
- Seccomp filters for syscall restriction
- Bridge networking or user-mode networking

---

This CLI reference provides comprehensive coverage of YOLO's capabilities, from basic VM lifecycle management to advanced security and performance tuning. For additional help on any command, use `yolo <command> --help`.