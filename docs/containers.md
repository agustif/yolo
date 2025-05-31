# Container Strategy for Crab-VMM

![status-experimental](https://img.shields.io/badge/status-experimental-orange)

**⚠️ Crab-VMM is pre-alpha research code.** It is *not* hardened, audited, or supported for any production workload. Expect breaking changes and security gaps. Use only in disposable test environments.

## Overview

Crab-VMM's container strategy bridges the gap between container workflows and micro-VM security by enabling direct execution of OCI container images within hardware-isolated virtual machines. This approach combines the familiar developer experience of containers with the superior security guarantees of hypervisor-based isolation.

## Motivation

Traditional containers rely on Linux namespaces and cgroups for isolation, which can be bypassed through kernel vulnerabilities or misconfigurations. Micro-VMs provide hardware-enforced isolation while maintaining container-like startup times and resource efficiency. Our container strategy enables:

- **Seamless Migration**: Existing container images run without modification
- **Enhanced Security**: Hardware-level isolation prevents container escapes
- **Performance**: Sub-100ms boot times rival container startup speeds
- **Ecosystem Compatibility**: Works with Docker Hub, Quay, and other OCI registries
- **Developer Productivity**: Familiar `docker run` workflows with VM-level security

## Architecture

```
┌─────────────────┐    ┌──────────────────┐    ┌─────────────────┐
│   Developer     │    │   YOLO CLI       │    │   Micro-VM      │
│                 │    │                  │    │                 │
│ yolo run        │───▶│ 1. Pull OCI      │───▶│ 4. Boot VM      │
│ --image         │    │    Image         │    │    with         │
│ alpine:latest   │    │ 2. Unpack        │    │    Container    │
│                 │    │    Layers        │    │    Rootfs       │
│                 │    │ 3. Build         │    │                 │
│                 │    │    Rootfs        │    │                 │
└─────────────────┘    └──────────────────┘    └─────────────────┘
```

## OCI Image Fundamentals

### Image Structure

An OCI image consists of:

1. **Manifest**: Describes the image layers and configuration
2. **Config**: Runtime metadata (entrypoint, environment, etc.)
3. **Layers**: Compressed filesystem diffs applied sequentially
4. **Index**: Content-addressed metadata for the image layout

### Layer Processing

Each layer is a compressed tarball containing:
- File additions, modifications, or deletions
- Whiteout files (`.wh.` prefixed) indicating deletions
- Metadata preserving permissions, ownership, and special files

### Storage Layout

```
oci-layout/
├── blobs/
│   └── sha256/
│       ├── <manifest-digest>
│       ├── <config-digest>
│       └── <layer-digest>...
├── index.json
└── oci-layout
```

## Registry Integration

### Supported Registries

- **Docker Hub**: `docker.io/library/alpine:latest`
- **Quay**: `quay.io/organization/image:tag`
- **GitHub Container Registry**: `ghcr.io/user/repo:latest`
- **Private Registries**: Custom authentication support

### Rust Implementation

Using the `oci-distribution` crate for registry operations:

```rust
use oci_distribution::{Client, Reference, secrets::RegistryAuth};

pub async fn pull_image(image_ref: &str) -> Result<ImageData, Error> {
    let mut client = Client::default();
    let reference: Reference = image_ref.parse()?;
    let auth = determine_auth(&reference)?;
    
    let image_data = client
        .pull(&reference, &auth, vec![
            "application/vnd.oci.image.manifest.v1+json".into()
        ])
        .await?;
    
    Ok(image_data)
}
```

### Authentication

Support for multiple authentication methods:
- **Anonymous**: For public images
- **Basic Auth**: Username/password authentication
- **Bearer Tokens**: Registry-specific tokens
- **Docker Config**: Read from `~/.docker/config.json`
- **Environment**: `REGISTRY_USERNAME`, `REGISTRY_PASSWORD`

## Layer Unpacking Strategies

### Sequential Extraction

Direct tar extraction with whiteout handling:

```rust
use tar::Archive;
use flate2::read::GzDecoder;

fn unpack_layer(data: &[u8], target: &Path) -> Result<(), Error> {
    let gz = GzDecoder::new(Cursor::new(data));
    let mut archive = Archive::new(gz);
    
    for entry in archive.entries()? {
        let mut file = entry?;
        let path = file.path()?;
        
        // Handle whiteout files
        if let Some(name) = path.file_name() {
            if name.to_string_lossy().starts_with(".wh.") {
                handle_whiteout(&path, target)?;
                continue;
            }
        }
        
        file.unpack_in(target)?;
    }
    
    Ok(())
}

fn handle_whiteout(whiteout_path: &Path, target: &Path) -> Result<(), Error> {
    let filename = whiteout_path.file_name().unwrap()
        .to_string_lossy()
        .strip_prefix(".wh.")
        .unwrap();
    
    let target_file = target.join(
        whiteout_path.parent().unwrap_or(Path::new(""))
    ).join(filename);
    
    if target_file.exists() {
        std::fs::remove_file(&target_file)?;
    }
    
    Ok(())
}
```

### Overlay Filesystem (Linux)

Use OverlayFS for efficient layer merging:

```bash
# Create overlay mount
mkdir -p /tmp/overlay/{lower,upper,work,merged}

# Mount layers as lower directories
mount -t overlay overlay \
  -o lowerdir=/layers/layer1:/layers/layer2:/layers/layer3,\
     upperdir=/tmp/overlay/upper,\
     workdir=/tmp/overlay/work \
  /tmp/overlay/merged

# Copy merged result
rsync -a /tmp/overlay/merged/ /target/rootfs/
umount /tmp/overlay/merged
```

## VMM Integration

### Rootfs Generation

Convert unpacked layers to VM-compatible filesystem:

#### SquashFS (Recommended)

```rust
use std::process::Command;

fn create_squashfs(source_dir: &Path, output: &Path) -> Result<(), Error> {
    let status = Command::new("mksquashfs")
        .arg(source_dir)
        .arg(output)
        .arg("-comp")
        .arg("zstd")
        .arg("-b")
        .arg("1M")
        .status()?;
    
    if !status.success() {
        return Err(Error::SquashfsCreation);
    }
    
    Ok(())
}
```

#### Ext4 Images

```rust
fn create_ext4_image(source_dir: &Path, output: &Path, size_mb: u64) -> Result<(), Error> {
    // Create sparse file
    let status = Command::new("truncate")
        .arg("-s")
        .arg(format!("{}M", size_mb))
        .arg(output)
        .status()?;
    
    if !status.success() {
        return Err(Error::ImageCreation);
    }
    
    // Format as ext4
    Command::new("mkfs.ext4")
        .arg("-F")
        .arg(output)
        .status()?;
    
    // Mount and copy data
    let temp_mount = tempdir()?;
    Command::new("mount")
        .arg("-o")
        .arg("loop")
        .arg(output)
        .arg(&temp_mount.path())
        .status()?;
    
    // Copy files
    Command::new("cp")
        .arg("-a")
        .arg(format!("{}/*", source_dir.display()))
        .arg(temp_mount.path())
        .status()?;
    
    // Unmount
    Command::new("umount")
        .arg(temp_mount.path())
        .status()?;
    
    Ok(())
}
```

### VM Configuration

Generate VM configuration from container metadata:

```rust
use crab_types::vm::VmConfig;

fn container_to_vm_config(
    image_config: &ImageConfig,
    rootfs_path: &Path,
) -> Result<VmConfig, Error> {
    let mut config = VmConfig::new();
    
    // Basic VM settings
    config.memory_size = parse_memory_limit(&image_config.config)?;
    config.vcpu_count = 1; // Default, can be overridden
    
    // Rootfs device
    config.add_device(DeviceConfig::VirtioBlk {
        path: rootfs_path.to_path_buf(),
        readonly: true,
    });
    
    // Network device (if needed)
    if requires_network(&image_config.config) {
        config.add_device(DeviceConfig::VirtioNet {
            mac: generate_mac_address(),
        });
    }
    
    // Kernel command line
    config.cmdline = build_cmdline(&image_config.config)?;
    
    Ok(config)
}

fn build_cmdline(container_config: &ContainerConfig) -> Result<String, Error> {
    let mut cmdline = vec![
        "console=ttyS0".to_string(),
        "root=/dev/vda".to_string(),
        "rw".to_string(),
        "init=/sbin/init".to_string(),
    ];
    
    // Add container-specific environment
    if let Some(env) = &container_config.env {
        for var in env {
            cmdline.push(format!("env.{}", var));
        }
    }
    
    Ok(cmdline.join(" "))
}
```

## Caching Strategy

### Layer Cache

Implement content-addressable layer storage:

```rust
use std::collections::HashMap;

pub struct LayerCache {
    cache_dir: PathBuf,
    manifest_cache: HashMap<String, CacheEntry>,
}

impl LayerCache {
    pub fn new(cache_dir: PathBuf) -> Self {
        Self {
            cache_dir,
            manifest_cache: HashMap::new(),
        }
    }
    
    pub fn get_layer(&self, digest: &str) -> Option<PathBuf> {
        let layer_path = self.cache_dir
            .join("layers")
            .join("sha256")
            .join(digest);
        
        if layer_path.exists() {
            Some(layer_path)
        } else {
            None
        }
    }
    
    pub fn store_layer(&self, digest: &str, data: &[u8]) -> Result<PathBuf, Error> {
        let layer_path = self.cache_dir
            .join("layers")
            .join("sha256")
            .join(digest);
        
        std::fs::create_dir_all(layer_path.parent().unwrap())?;
        std::fs::write(&layer_path, data)?;
        
        Ok(layer_path)
    }
    
    pub fn get_unpacked_layer(&self, digest: &str) -> Option<PathBuf> {
        let unpacked_path = self.cache_dir
            .join("unpacked")
            .join("sha256")
            .join(digest);
        
        if unpacked_path.exists() {
            Some(unpacked_path)
        } else {
            None
        }
    }
}
```

### Image Cache

Cache complete rootfs images:

```rust
pub struct ImageCache {
    cache_dir: PathBuf,
}

impl ImageCache {
    pub fn get_rootfs(&self, image_ref: &str, tag: &str) -> Option<PathBuf> {
        let cache_key = format!("{}:{}", image_ref.replace('/', "_"), tag);
        let rootfs_path = self.cache_dir
            .join("rootfs")
            .join(format!("{}.squashfs", cache_key));
        
        if rootfs_path.exists() {
            Some(rootfs_path)
        } else {
            None
        }
    }
    
    pub fn store_rootfs(&self, image_ref: &str, tag: &str, rootfs: &Path) -> Result<(), Error> {
        let cache_key = format!("{}:{}", image_ref.replace('/', "_"), tag);
        let target_path = self.cache_dir
            .join("rootfs")
            .join(format!("{}.squashfs", cache_key));
        
        std::fs::create_dir_all(target_path.parent().unwrap())?;
        std::fs::copy(rootfs, &target_path)?;
        
        Ok(())
    }
}
```

## Performance Optimizations

### Parallel Downloads

Download multiple layers concurrently:

```rust
use tokio::task::JoinSet;

async fn download_layers_parallel(
    client: &Client,
    layers: Vec<LayerDescriptor>,
    max_concurrent: usize,
) -> Result<Vec<LayerData>, Error> {
    let mut join_set = JoinSet::new();
    let semaphore = Arc::new(Semaphore::new(max_concurrent));
    
    for layer in layers {
        let client = client.clone();
        let permit = semaphore.clone().acquire_owned().await?;
        
        join_set.spawn(async move {
            let _permit = permit;
            download_layer(&client, &layer).await
        });
    }
    
    let mut results = Vec::new();
    while let Some(result) = join_set.join_next().await {
        results.push(result??);
    }
    
    Ok(results)
}
```

### Fast Unpacking

Use optimized unpacking for common base images:

```rust
// Pre-built base images for instant startup
const FAST_BASES: &[&str] = &[
    "alpine:latest",
    "alpine:3.18",
    "scratch",
    "distroless/static",
    "ubuntu:22.04",
];

fn is_fast_base(image_ref: &str) -> bool {
    FAST_BASES.iter().any(|&base| image_ref.contains(base))
}

async fn fast_unpack_base(image_ref: &str) -> Result<PathBuf, Error> {
    let base_name = extract_base_name(image_ref);
    let prebuilt_path = get_prebuilt_path(&base_name);
    
    if prebuilt_path.exists() {
        return Ok(prebuilt_path);
    }
    
    // Fall back to normal unpacking
    normal_unpack(image_ref).await
}
```

### Memory-Mapped I/O

Use memory mapping for large layer files:

```rust
use memmap2::MmapOptions;

fn fast_layer_copy(source: &Path, target: &Path) -> Result<(), Error> {
    let source_file = File::open(source)?;
    let mmap = unsafe { MmapOptions::new().map(&source_file)? };
    
    let mut target_file = File::create(target)?;
    target_file.write_all(&mmap)?;
    target_file.sync_all()?;
    
    Ok(())
}
```

## Security Considerations

### Image Verification

Implement signature verification for container images:

```rust
use sigstore::cosign::{Client as CosignClient, Config};

async fn verify_image_signature(
    image_ref: &str,
    public_key: &[u8],
) -> Result<bool, Error> {
    let cosign = CosignClient::new(Config::default());
    let reference: Reference = image_ref.parse()?;
    
    let verification = cosign
        .verify_blob(public_key, &[], &[])
        .await?;
    
    Ok(verification.is_success())
}
```

### Content Trust

Validate image integrity and authenticity:

```rust
use sha2::{Sha256, Digest};

fn verify_layer_integrity(data: &[u8], expected_digest: &str) -> Result<bool, Error> {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let digest = format!("sha256:{:x}", hasher.finalize());
    
    Ok(digest == expected_digest)
}

fn scan_for_vulnerabilities(rootfs: &Path) -> Result<ScanReport, Error> {
    // Integration with vulnerability scanners
    // - Trivy
    // - Grype  
    // - Clair
    todo!("Implement vulnerability scanning")
}
```

### Sandbox Integration

Apply additional security constraints:

```rust
fn apply_container_sandbox(config: &mut VmConfig) -> Result<(), Error> {
    // Read-only root filesystem
    config.devices.iter_mut()
        .filter(|d| matches!(d, DeviceConfig::VirtioBlk { .. }))
        .for_each(|d| {
            if let DeviceConfig::VirtioBlk { readonly, .. } = d {
                *readonly = true;
            }
        });
    
    // Minimal network access
    config.network_mode = NetworkMode::UserMode;
    
    // Resource limits
    config.memory_limit = Some(config.memory_size);
    config.cpu_limit = Some(100); // 100% of allocated vCPUs
    
    Ok(())
}
```

## CLI Integration

### Container-Native Commands

Extend YOLO CLI with container-specific operations:

```bash
# Run container image directly
yolo run --image alpine:latest --mem 256M --cpus 1

# Pull and cache image without running
yolo pull alpine:latest

# List cached images
yolo images

# Remove cached images
yolo rmi alpine:latest

# Build rootfs from container
yolo build --image alpine:latest --output rootfs.squashfs

# Import Docker image
docker save myapp:latest | yolo import --name myapp-vm

# Export VM as container
yolo export vm-id --output myapp-vm.tar
```

### Configuration Examples

Container-focused VM configuration:

```yaml
# container-vm.yaml
apiVersion: crab/v1
kind: VirtualMachine
metadata:
  name: web-server
spec:
  image: nginx:alpine
  resources:
    memory: 512Mi
    cpu: 1000m
  devices:
    - type: virtio-net
      mode: nat
    - type: virtio-blk
      source: ./nginx-data
      mountPath: /var/www/html
  security:
    readOnlyRootfs: true
    runAsNonRoot: true
    sandbox: strict
```

### Batch Operations

Support for multi-container deployments:

```bash
# Deploy multiple containers
yolo deploy --file docker-compose.yml

# Scale services
yolo scale web-server=3

# Update container image
yolo rolling-update web-server --image nginx:latest
```

## Advanced Features

### Init System Integration

Support for proper init systems in container VMs:

```rust
fn setup_init_system(rootfs: &Path, init_type: InitType) -> Result<(), Error> {
    match init_type {
        InitType::Systemd => setup_systemd(rootfs),
        InitType::OpenRC => setup_openrc(rootfs),
        InitType::S6 => setup_s6(rootfs),
        InitType::Tini => setup_tini(rootfs),
        InitType::None => Ok(()),
    }
}

fn setup_tini(rootfs: &Path) -> Result<(), Error> {
    let tini_path = rootfs.join("sbin/tini");
    
    // Download and install tini
    download_tini(&tini_path)?;
    
    // Set as init
    let init_path = rootfs.join("sbin/init");
    std::fs::hard_link(&tini_path, &init_path)?;
    
    Ok(())
}
```

### Multi-Stage Build Support

Handle multi-stage Dockerfile builds:

```rust
fn extract_final_stage(
    image_config: &ImageConfig,
) -> Result<Vec<LayerDescriptor>, Error> {
    let history = &image_config.history;
    
    // Find COPY --from instructions
    let mut final_layers = Vec::new();
    let mut current_stage = 0;
    
    for entry in history {
        if entry.created_by.contains("COPY --from=") {
            // Extract from previous stage
            continue;
        }
        
        if !entry.empty_layer {
            final_layers.push(LayerDescriptor {
                digest: entry.digest.clone(),
                size: entry.size,
            });
        }
    }
    
    Ok(final_layers)
}
```

### Volume and Bind Mount Support

Handle container volumes in VM context:

```rust
fn setup_volumes(
    config: &mut VmConfig,
    container_config: &ContainerConfig,
) -> Result<(), Error> {
    for volume in &container_config.volumes {
        match volume {
            Volume::Anonymous { target } => {
                let volume_path = create_anonymous_volume()?;
                config.add_device(DeviceConfig::VirtioBlk {
                    path: volume_path,
                    readonly: false,
                    mount_point: Some(target.clone()),
                });
            }
            Volume::Named { name, target } => {
                let volume_path = get_named_volume(name)?;
                config.add_device(DeviceConfig::VirtioBlk {
                    path: volume_path,
                    readonly: false,
                    mount_point: Some(target.clone()),
                });
            }
            Volume::BindMount { source, target } => {
                config.add_device(DeviceConfig::VirtioFs {
                    source: source.clone(),
                    target: target.clone(),
                    readonly: false,
                });
            }
        }
    }
    
    Ok(())
}
```

## Best Practices

### Image Selection

Choose optimal base images:

1. **Minimal Images**: Prefer `alpine`, `distroless`, or `scratch`
2. **Single Purpose**: One service per container/VM
3. **Layer Optimization**: Minimize layer count and size
4. **Security**: Use official, signed images

### Performance Tuning

1. **Memory Sizing**: Match container memory limits
2. **CPU Allocation**: 1-2 vCPUs for most workloads
3. **Storage**: Use SquashFS for read-only workloads
4. **Caching**: Enable aggressive layer caching

### Security Hardening

1. **Read-Only Root**: Enable `readOnlyRootfs` where possible
2. **Non-Root User**: Run as unprivileged user
3. **Minimal Capabilities**: Drop unnecessary Linux capabilities
4. **Network Isolation**: Use VM-level network segmentation

### Monitoring and Debugging

1. **Metrics Collection**: Monitor VM and container metrics
2. **Log Aggregation**: Centralize logs from all VMs
3. **Health Checks**: Implement proper readiness/liveness probes
4. **Resource Limits**: Set and monitor resource constraints

## Migration Guides

### From Docker

```bash
# Export existing container
docker export myapp > myapp.tar

# Import to YOLO
yolo import --tarball myapp.tar --name myapp-vm

# Or pull image directly
yolo run --image myapp:latest
```

### From Kubernetes

```yaml
# Convert Kubernetes Pod to VM config
apiVersion: crab/v1
kind: VirtualMachine
metadata:
  name: converted-pod
spec:
  image: nginx:1.21
  resources:
    memory: 512Mi    # From Pod.spec.containers[].resources.limits.memory
    cpu: 500m        # From Pod.spec.containers[].resources.limits.cpu
  env:
    - name: ENV_VAR
      value: "value"
  ports:
    - containerPort: 80
      hostPort: 8080
```

### From Docker Compose

```bash
# Convert docker-compose.yml
yolo convert --from docker-compose.yml --to yolo-stack.yml

# Deploy converted stack
yolo deploy --file yolo-stack.yml
```

## Future Enhancements

1. **OCI Runtime Compatibility**: Support for OCI runtime spec
2. **Buildah Integration**: Native image building capabilities
3. **Registry Proxy**: Built-in registry caching proxy
4. **Image Streaming**: Stream container images during boot
5. **Delta Updates**: Incremental image updates
6. **Multi-Architecture**: Support for ARM64 and x86_64 images

This container strategy positions Crab-VMM as a secure, performant alternative to traditional container runtimes while maintaining compatibility with the existing container ecosystem.