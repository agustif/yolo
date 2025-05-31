# VM Security Architecture for Crab-VMM

![status-experimental](https://img.shields.io/badge/status-experimental-orange)

**⚠️ Crab-VMM is pre-alpha research code.** It is *not* hardened, audited, or supported for any production workload. Expect breaking changes and security gaps. Use only in disposable test environments.

## Executive Summary

Crab-VMM employs a thread-based micro-VM architecture that balances performance with security isolation. While traditional hypervisors like Firecracker use one process per VM for maximum isolation, Crab-VMM's single-binary approach requires sophisticated thread-level sandboxing to achieve comparable security guarantees. This document outlines the comprehensive security strategy for maintaining strong isolation boundaries between VMs while preserving the operational benefits of a unified process model.

## Threat Model

### Attack Vectors

1. **Guest-to-Host Escape**: Malicious guest code exploiting hypervisor vulnerabilities
2. **VM-to-VM Lateral Movement**: Compromised VM affecting other VMs in the same process
3. **Resource Exhaustion**: One VM consuming excessive host resources
4. **Privilege Escalation**: Breaking out of VM sandbox to gain host privileges
5. **Information Disclosure**: Memory leakage between VM contexts
6. **Denial of Service**: VM causing hypervisor instability

### Adversary Capabilities

- **Untrusted Guest Code**: Assume all guest code is potentially malicious
- **Kernel Exploits**: Guest may exploit vulnerabilities in emulated devices
- **Memory Corruption**: Buffer overflows in VMM device handlers
- **Side-Channel Attacks**: Timing attacks, cache attacks, speculative execution
- **Resource Abuse**: Excessive I/O, memory allocation, CPU consumption

## Architecture Overview

### Single-Binary vs Process-Per-VM

#### Traditional Process-Per-VM (Firecracker Model)

```
┌─────────────┐  ┌─────────────┐  ┌─────────────┐
│   VM-1      │  │   VM-2      │  │   VM-3      │
│   Process   │  │   Process   │  │   Process   │
├─────────────┤  ├─────────────┤  ├─────────────┤
│ Hypervisor  │  │ Hypervisor  │  │ Hypervisor  │
│ HVF/KVM     │  │ HVF/KVM     │  │ HVF/KVM     │
│ Memory Mgmt │  │ Memory Mgmt │  │ Memory Mgmt │
│ Device Emu  │  │ Device Emu  │  │ Device Emu  │
└─────────────┘  └─────────────┘  └─────────────┘
```

**Benefits**:
- Strong process-level isolation
- Independent memory spaces
- OS-enforced resource limits
- Crash isolation

**Drawbacks**:
- Higher memory overhead per VM
- Complex inter-VM coordination
- Slower VM creation/destruction

#### Crab-VMM Thread-Based Model

```
┌─────────────────────────────────────────────────┐
│                YOLO Process                     │
├─────────────┬─────────────┬─────────────────────┤
│   VM-1      │   VM-2      │    Control          │
│   Thread    │   Thread    │    Thread           │
│   Group     │   Group     │                     │
├─────────────┼─────────────┼─────────────────────┤
│ Sandbox-1   │ Sandbox-2   │  Registry/Metrics   │
│ Seccomp-1   │ Seccomp-2   │  API Server         │
│ Namespace-1 │ Namespace-2 │  CLI Handler        │
│ CGroup-1    │ CGroup-2    │                     │
└─────────────┴─────────────┴─────────────────────┘
```

**Benefits**:
- Lower memory overhead
- Faster VM creation
- Simplified management
- Shared infrastructure

**Security Challenges**:
- Shared address space
- Thread-level isolation complexity  
- Blast radius concerns
- Resource contention

## Thread-Based Isolation Strategy

### Per-VM Thread Groups

Each VM operates within its own thread group with dedicated:

1. **vCPU Worker Threads**: Execute guest code
2. **Device Emulation Threads**: Handle virtio devices
3. **I/O Completion Threads**: Async disk/network operations
4. **Memory Management**: Dedicated guest memory regions

```rust
struct VmThreadGroup {
    vm_id: VmId,
    vcpu_threads: Vec<VcpuThread>,
    device_threads: HashMap<DeviceId, DeviceThread>,
    io_thread: IoThread,
    security_context: SecurityContext,
}

struct SecurityContext {
    sandbox_profile: SandboxProfile,
    seccomp_filter: SeccompFilter,
    resource_limits: ResourceLimits,
    namespace_config: NamespaceConfig,
}
```

### Memory Isolation

#### Guest Memory Segregation

```rust
struct VmMemoryContext {
    guest_memory: Arc<GuestMemoryMmap>,
    memory_range: MemoryRange,
    protection_flags: ProtectionFlags,
}

impl VmMemoryContext {
    fn isolate_from_host(&self) -> Result<(), SecurityError> {
        // Use separate memory mappings for each VM
        let flags = MAP_PRIVATE | MAP_ANONYMOUS | MAP_POPULATE;
        let addr = mmap(
            null_mut(),
            self.memory_range.size(),
            PROT_READ | PROT_WRITE,
            flags,
            -1,
            0
        )?;
        
        // Apply hardware memory protection
        self.apply_memory_protection(addr)?;
        Ok(())
    }
    
    fn validate_guest_access(&self, gpa: u64, size: u64) -> bool {
        let range = self.memory_range;
        gpa >= range.start && (gpa + size) <= range.end
    }
}
```

#### Address Space Layout Randomization

```rust
fn randomize_guest_memory_layout(vm_id: VmId) -> MemoryLayout {
    let mut rng = OsRng;
    let base_offset = rng.gen_range(0..0x1000_0000_0000u64) & !0xFFFF;
    
    MemoryLayout {
        guest_ram_base: 0x8000_0000 + base_offset,
        device_mmio_base: 0x1000_0000 + base_offset,
        guest_kernel_base: 0x1000_0000 + base_offset,
    }
}
```

## Platform-Specific Security

### Linux Security Model

#### Seccomp Filters per Thread Group

```rust
use seccomp::{ScmpFilterContext, ScmpAction, ScmpSyscall};

fn apply_vm_seccomp_filter(vm_id: VmId) -> Result<(), SecurityError> {
    let ctx = ScmpFilterContext::new_filter(ScmpAction::Errno(1))?;
    
    // Whitelist essential syscalls only
    let allowed_syscalls = [
        ScmpSyscall::read,
        ScmpSyscall::write,
        ScmpSyscall::exit,
        ScmpSyscall::exit_group,
        ScmpSyscall::futex,
        ScmpSyscall::mmap,
        ScmpSyscall::munmap,
        ScmpSyscall::ioctl, // For KVM operations
    ];
    
    for syscall in &allowed_syscalls {
        ctx.add_rule(ScmpAction::Allow, *syscall, vec![])?;
    }
    
    // Apply filter to current thread
    ctx.load()?;
    
    tracing::info!("Applied seccomp filter for VM {}", vm_id);
    Ok(())
}
```

#### Linux Namespaces per VM

```rust
use nix::sched::{unshare, CloneFlags};
use nix::unistd::{chroot, setuid, setgid};

fn create_vm_namespace(vm_id: VmId) -> Result<(), SecurityError> {
    // Create new user namespace
    unshare(CloneFlags::CLONE_NEWUSER | 
            CloneFlags::CLONE_NEWNS | 
            CloneFlags::CLONE_NEWPID)?;
    
    // Map to unprivileged user
    let uid_map = format!("0 {} 1", 10000 + vm_id.as_u32());
    std::fs::write("/proc/self/uid_map", uid_map)?;
    std::fs::write("/proc/self/setgroups", "deny")?;
    
    // Create jail directory
    let jail_path = format!("/var/lib/yolo/jail/{}", vm_id);
    std::fs::create_dir_all(&jail_path)?;
    
    // Chroot to jail
    chroot(jail_path.as_str())?;
    
    // Drop privileges
    setgid(nix::unistd::Gid::from_raw(65534))?; // nobody
    setuid(nix::unistd::Uid::from_raw(65534))?; // nobody
    
    Ok(())
}
```

#### CGroups v2 Resource Isolation

```rust
use std::fs::File;
use std::io::Write;

struct CGroupManager {
    cgroup_root: PathBuf,
}

impl CGroupManager {
    fn create_vm_cgroup(&self, vm_id: VmId, limits: &ResourceLimits) -> Result<(), SecurityError> {
        let cgroup_path = self.cgroup_root.join(format!("yolo_vm_{}", vm_id));
        std::fs::create_dir_all(&cgroup_path)?;
        
        // Memory limit
        let memory_max = cgroup_path.join("memory.max");
        File::create(memory_max)?.write_all(limits.memory_bytes.to_string().as_bytes())?;
        
        // CPU limit (in microseconds per 100ms period)
        let cpu_max = cgroup_path.join("cpu.max");
        let cpu_quota = format!("{} 100000", limits.cpu_quota_us);
        File::create(cpu_max)?.write_all(cpu_quota.as_bytes())?;
        
        // Add current thread to cgroup
        let procs = cgroup_path.join("cgroup.procs");
        File::create(procs)?.write_all(std::process::id().to_string().as_bytes())?;
        
        tracing::info!("Created cgroup for VM {} with limits {:?}", vm_id, limits);
        Ok(())
    }
    
    fn monitor_vm_resources(&self, vm_id: VmId) -> ResourceUsage {
        let cgroup_path = self.cgroup_root.join(format!("yolo_vm_{}", vm_id));
        
        let memory_current = std::fs::read_to_string(cgroup_path.join("memory.current"))
            .unwrap_or_default()
            .trim()
            .parse::<u64>()
            .unwrap_or(0);
            
        let cpu_stats = std::fs::read_to_string(cgroup_path.join("cpu.stat"))
            .unwrap_or_default();
            
        ResourceUsage {
            memory_bytes: memory_current,
            cpu_time_us: parse_cpu_time(&cpu_stats),
        }
    }
}
```

### macOS Security Model

#### Sandbox Profiles per VM

```rust
use core_foundation::string::CFString;
use security_framework::os::macos::sandbox;

fn apply_macos_sandbox(vm_id: VmId) -> Result<(), SecurityError> {
    let profile = format!(r#"
(version 1)
(deny default)
(import "system.sb")

; Allow HVF operations
(allow iokit-open (iokit-user-client-class "AppleHVClient"))
(allow mach-lookup (global-name "com.apple.security.sandbox"))

; Allow file access to VM-specific directory only
(allow file-read* file-write* 
    (subpath "/var/lib/yolo/vm/{}"))

; Allow network only if explicitly configured
{}

; Allow basic system operations
(allow process-info-pidinfo (target self))
(allow sysctl-read)
(allow mach-lookup (global-name "com.apple.system.logger"))
"#, vm_id, if needs_network(vm_id) { 
    "(allow network*)"
} else { 
    "(deny network*)"
});

    let profile_cstr = std::ffi::CString::new(profile)?;
    
    unsafe {
        let result = sandbox::sandbox_init(
            profile_cstr.as_ptr(),
            0, // flags
            std::ptr::null_mut()
        );
        
        if result != 0 {
            return Err(SecurityError::SandboxFailed);
        }
    }
    
    tracing::info!("Applied macOS sandbox for VM {}", vm_id);
    Ok(())
}
```

#### Entitlement Restrictions

```xml
<!-- crab-vmm.entitlements -->
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>com.apple.vm.hypervisor</key>
    <true/>
    <key>com.apple.security.cs.allow-jit</key>
    <true/>
    <key>com.apple.security.cs.disable-library-validation</key>
    <false/>
    <key>com.apple.security.sandbox</key>
    <true/>
    <key>com.apple.security.network.client</key>
    <true/>
    <key>com.apple.security.files.user-selected.read-write</key>
    <true/>
</dict>
</plist>
```

## Hypervisor Security

### Safe FFI Boundaries

```rust
mod safe_hvf {
    use crate::hvf::ffi;
    
    pub struct SafeVm {
        handle: ffi::hv_vm_t,
        memory_regions: Vec<MemoryRegion>,
    }
    
    impl SafeVm {
        pub fn create() -> Result<Self, HypervisorError> {
            let mut handle = std::ptr::null_mut();
            
            let result = unsafe { ffi::hv_vm_create(&mut handle) };
            if result != 0 {
                return Err(HypervisorError::VmCreationFailed(result));
            }
            
            Ok(SafeVm {
                handle,
                memory_regions: Vec::new(),
            })
        }
        
        pub fn map_memory(&mut self, gpa: u64, size: u64, flags: u32) -> Result<(), HypervisorError> {
            // Validate parameters
            if size == 0 || size > MAX_GUEST_MEMORY {
                return Err(HypervisorError::InvalidParameter);
            }
            
            if gpa % PAGE_SIZE != 0 || size % PAGE_SIZE != 0 {
                return Err(HypervisorError::InvalidAlignment);
            }
            
            // Check for overlaps with existing regions
            for region in &self.memory_regions {
                if regions_overlap(gpa, size, region.gpa, region.size) {
                    return Err(HypervisorError::MemoryOverlap);
                }
            }
            
            // Allocate host memory with guard pages
            let host_memory = allocate_guarded_memory(size)?;
            
            let result = unsafe {
                ffi::hv_vm_map(self.handle, host_memory, gpa, size, flags)
            };
            
            if result != 0 {
                unsafe { deallocate_memory(host_memory, size) };
                return Err(HypervisorError::MappingFailed(result));
            }
            
            self.memory_regions.push(MemoryRegion {
                gpa,
                hva: host_memory as u64,
                size,
                flags,
            });
            
            Ok(())
        }
    }
    
    impl Drop for SafeVm {
        fn drop(&mut self) {
            // Clean up all memory mappings
            for region in &self.memory_regions {
                unsafe {
                    ffi::hv_vm_unmap(self.handle, region.gpa, region.size);
                    deallocate_memory(region.hva as *mut u8, region.size);
                }
            }
            
            unsafe {
                ffi::hv_vm_destroy(self.handle);
            }
        }
    }
}
```

### Guest Memory Validation

```rust
struct MemoryValidator {
    allowed_ranges: Vec<MemoryRange>,
    guard_pages: HashSet<u64>,
}

impl MemoryValidator {
    fn validate_guest_access(&self, gpa: u64, size: u64, access_type: AccessType) -> Result<(), MemoryError> {
        // Check if access is within allowed ranges
        let access_range = MemoryRange::new(gpa, size);
        let mut found_valid_range = false;
        
        for allowed_range in &self.allowed_ranges {
            if allowed_range.contains(&access_range) {
                found_valid_range = true;
                break;
            }
        }
        
        if !found_valid_range {
            return Err(MemoryError::AccessViolation { gpa, size });
        }
        
        // Check for guard page access
        let page_start = gpa & !PAGE_MASK;
        let page_end = (gpa + size + PAGE_SIZE - 1) & !PAGE_MASK;
        
        for page in (page_start..page_end).step_by(PAGE_SIZE as usize) {
            if self.guard_pages.contains(&page) {
                return Err(MemoryError::GuardPageAccess { page });
            }
        }
        
        // Validate access type
        match access_type {
            AccessType::Execute => {
                if !self.is_executable_range(gpa) {
                    return Err(MemoryError::ExecuteViolation { gpa });
                }
            }
            AccessType::Write => {
                if self.is_readonly_range(gpa) {
                    return Err(MemoryError::WriteViolation { gpa });
                }
            }
            AccessType::Read => {
                // Read access generally allowed if in valid range
            }
        }
        
        Ok(())
    }
}
```

## Device Emulation Security

### Virtio Device Isolation

```rust
struct SecureVirtioDevice {
    device_type: VirtioDeviceType,
    mmio_range: MemoryRange,
    queue_regions: Vec<QueueRegion>,
    access_validator: DeviceAccessValidator,
}

impl SecureVirtioDevice {
    fn handle_mmio_access(&mut self, offset: u64, data: &[u8], is_write: bool) -> Result<(), DeviceError> {
        // Validate MMIO access
        self.access_validator.validate_mmio_access(offset, data.len(), is_write)?;
        
        // Rate limit accesses to prevent DoS
        if !self.access_validator.check_rate_limit() {
            return Err(DeviceError::RateLimitExceeded);
        }
        
        // Sanitize data
        let sanitized_data = self.sanitize_mmio_data(data)?;
        
        match offset {
            VIRTIO_MMIO_DEVICE_FEATURES => {
                if is_write {
                    return Err(DeviceError::ReadOnlyRegister);
                }
                self.handle_features_read(&sanitized_data)
            }
            VIRTIO_MMIO_DEVICE_STATUS => {
                if is_write {
                    self.handle_status_write(&sanitized_data)
                } else {
                    self.handle_status_read(&sanitized_data)
                }
            }
            _ => {
                // Log unexpected accesses for security monitoring
                tracing::warn!("Unexpected MMIO access: offset={:#x}, size={}, write={}", 
                    offset, data.len(), is_write);
                Err(DeviceError::InvalidRegister)
            }
        }
    }
    
    fn sanitize_mmio_data(&self, data: &[u8]) -> Result<Vec<u8>, DeviceError> {
        // Validate data size
        if data.len() > MAX_MMIO_ACCESS_SIZE {
            return Err(DeviceError::InvalidAccessSize);
        }
        
        // Check for malicious patterns
        for &byte in data {
            if self.is_malicious_pattern(byte) {
                return Err(DeviceError::MaliciousData);
            }
        }
        
        Ok(data.to_vec())
    }
}
```

### Queue Processing Security

```rust
struct SecureVirtQueue {
    queue_size: u16,
    desc_table: GuestAddress,
    avail_ring: GuestAddress,
    used_ring: GuestAddress,
    processed_count: u64,
    security_limits: QueueSecurityLimits,
}

impl SecureVirtQueue {
    fn process_available_descriptors(&mut self, guest_memory: &GuestMemoryMmap) -> Result<(), DeviceError> {
        let mut processed_this_batch = 0;
        
        while self.has_available_descriptors()? && 
              processed_this_batch < self.security_limits.max_batch_size {
            
            let desc_chain = self.get_next_descriptor_chain(guest_memory)?;
            
            // Validate descriptor chain
            self.validate_descriptor_chain(&desc_chain)?;
            
            // Process with bounds checking
            self.process_descriptor_chain_safe(&desc_chain, guest_memory)?;
            
            processed_this_batch += 1;
            self.processed_count += 1;
            
            // Check for excessive processing (DoS protection)
            if self.processed_count > self.security_limits.max_total_processed {
                return Err(DeviceError::ProcessingLimitExceeded);
            }
        }
        
        Ok(())
    }
    
    fn validate_descriptor_chain(&self, chain: &DescriptorChain) -> Result<(), DeviceError> {
        // Limit chain length to prevent infinite loops
        if chain.len() > self.security_limits.max_chain_length {
            return Err(DeviceError::ChainTooLong);
        }
        
        // Validate each descriptor
        for desc in chain.descriptors() {
            // Check descriptor is within guest memory
            if !self.is_valid_guest_address(desc.addr, desc.len) {
                return Err(DeviceError::InvalidDescriptorAddress);
            }
            
            // Check for buffer overflow potential
            if desc.len > self.security_limits.max_descriptor_size {
                return Err(DeviceError::DescriptorTooLarge);
            }
            
            // Validate flags
            if desc.flags & !VALID_DESCRIPTOR_FLAGS != 0 {
                return Err(DeviceError::InvalidDescriptorFlags);
            }
        }
        
        Ok(())
    }
}
```

## Resource Management Security

### Memory Limits and Monitoring

```rust
struct VmResourceMonitor {
    vm_id: VmId,
    memory_limit: u64,
    cpu_quota: Duration,
    io_bandwidth_limit: u64,
    current_usage: ResourceUsage,
    violation_count: u32,
}

impl VmResourceMonitor {
    fn check_memory_allocation(&mut self, size: u64) -> Result<(), ResourceError> {
        let new_total = self.current_usage.memory_bytes + size;
        
        if new_total > self.memory_limit {
            self.violation_count += 1;
            
            if self.violation_count > MAX_VIOLATIONS {
                // Kill VM for repeated violations
                return Err(ResourceError::VmTerminated);
            }
            
            return Err(ResourceError::MemoryLimitExceeded);
        }
        
        self.current_usage.memory_bytes = new_total;
        Ok(())
    }
    
    fn check_cpu_usage(&mut self, duration: Duration) -> Result<(), ResourceError> {
        if duration > self.cpu_quota {
            tracing::warn!("VM {} exceeded CPU quota: {:?} > {:?}", 
                self.vm_id, duration, self.cpu_quota);
            
            // Throttle VM
            self.throttle_vm()?;
            return Err(ResourceError::CpuQuotaExceeded);
        }
        
        Ok(())
    }
    
    fn throttle_vm(&self) -> Result<(), ResourceError> {
        // Pause vCPU threads temporarily
        for vcpu in self.get_vcpu_threads() {
            vcpu.pause(Duration::from_millis(100))?;
        }
        Ok(())
    }
}
```

### I/O Rate Limiting

```rust
struct IoRateLimiter {
    read_tokens: TokenBucket,
    write_tokens: TokenBucket,
    bandwidth_limit: u64,
}

impl IoRateLimiter {
    fn check_read_request(&mut self, size: u64) -> Result<(), IoError> {
        if !self.read_tokens.try_consume(size) {
            return Err(IoError::RateLimitExceeded);
        }
        Ok(())
    }
    
    fn check_write_request(&mut self, size: u64) -> Result<(), IoError> {
        if !self.write_tokens.try_consume(size) {
            return Err(IoError::RateLimitExceeded);
        }
        Ok(())
    }
}

struct TokenBucket {
    tokens: u64,
    capacity: u64,
    refill_rate: u64,
    last_refill: Instant,
}

impl TokenBucket {
    fn try_consume(&mut self, amount: u64) -> bool {
        self.refill();
        
        if self.tokens >= amount {
            self.tokens -= amount;
            true
        } else {
            false
        }
    }
    
    fn refill(&mut self) {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_refill);
        let new_tokens = (elapsed.as_millis() as u64 * self.refill_rate) / 1000;
        
        self.tokens = (self.tokens + new_tokens).min(self.capacity);
        self.last_refill = now;
    }
}
```

## Audit and Monitoring

### Security Event Logging

```rust
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug)]
struct SecurityEvent {
    timestamp: SystemTime,
    vm_id: VmId,
    event_type: SecurityEventType,
    severity: Severity,
    details: serde_json::Value,
}

#[derive(Serialize, Deserialize, Debug)]
enum SecurityEventType {
    MemoryViolation,
    SyscallViolation,
    ResourceLimitExceeded,
    UnexpectedVmExit,
    DeviceAccessViolation,
    NetworkSecurityEvent,
}

struct SecurityAuditor {
    event_log: Arc<Mutex<VecDeque<SecurityEvent>>>,
    alert_thresholds: HashMap<SecurityEventType, u32>,
}

impl SecurityAuditor {
    fn log_security_event(&self, vm_id: VmId, event_type: SecurityEventType, details: impl Serialize) {
        let event = SecurityEvent {
            timestamp: SystemTime::now(),
            vm_id,
            event_type: event_type.clone(),
            severity: self.determine_severity(&event_type),
            details: serde_json::to_value(details).unwrap_or_default(),
        };
        
        // Log to system logger
        match event.severity {
            Severity::Critical => tracing::error!("Security event: {:?}", event),
            Severity::High => tracing::warn!("Security event: {:?}", event),
            Severity::Medium => tracing::info!("Security event: {:?}", event),
            Severity::Low => tracing::debug!("Security event: {:?}", event),
        }
        
        // Store in memory buffer
        let mut log = self.event_log.lock().unwrap();
        log.push_back(event.clone());
        
        // Keep only recent events
        while log.len() > MAX_EVENTS_IN_MEMORY {
            log.pop_front();
        }
        
        // Check for alert conditions
        self.check_alert_conditions(&event_type);
    }
    
    fn check_alert_conditions(&self, event_type: &SecurityEventType) {
        let recent_events = self.count_recent_events(event_type, Duration::from_mins(5));
        
        if let Some(&threshold) = self.alert_thresholds.get(event_type) {
            if recent_events >= threshold {
                self.trigger_security_alert(event_type, recent_events);
            }
        }
    }
    
    fn trigger_security_alert(&self, event_type: &SecurityEventType, count: u32) {
        tracing::error!("SECURITY ALERT: {} events of type {:?} in last 5 minutes", 
            count, event_type);
        
        // Could integrate with external alerting systems here
        // - PagerDuty
        // - Slack webhooks  
        // - Email notifications
        // - SIEM systems
    }
}
```

### Performance Monitoring

```rust
struct SecurityMetrics {
    seccomp_violations: Counter,
    memory_violations: Counter,
    cpu_throttling_events: Counter,
    io_rate_limit_hits: Counter,
    vm_exits_per_second: Gauge,
}

impl SecurityMetrics {
    fn record_seccomp_violation(&self, vm_id: VmId, syscall: i32) {
        self.seccomp_violations.inc();
        tracing::warn!("Seccomp violation in VM {}: syscall {}", vm_id, syscall);
    }
    
    fn record_memory_violation(&self, vm_id: VmId, gpa: u64, size: u64) {
        self.memory_violations.inc();
        tracing::error!("Memory violation in VM {}: GPA {:#x}, size {}", vm_id, gpa, size);
    }
    
    fn update_vm_exit_rate(&self, vm_id: VmId, rate: f64) {
        self.vm_exits_per_second.set(rate);
        
        // Alert on unusually high exit rates (potential DoS)
        if rate > HIGH_EXIT_RATE_THRESHOLD {
            tracing::warn!("High VM exit rate for VM {}: {}/sec", vm_id, rate);
        }
    }
}
```

## Best Practices

### Secure Defaults

1. **Principle of Least Privilege**: VMs start with minimal permissions
2. **Defense in Depth**: Multiple security layers (sandbox + seccomp + cgroups)
3. **Fail Secure**: Security