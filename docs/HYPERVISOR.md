# Apple Hypervisor Framework Documentation

![status-experimental](https://img.shields.io/badge/status-experimental-orange)

**⚠️ Crab-VMM is pre-alpha research code.** It is *not* hardened, audited, or supported for any production workload. Expect breaking changes and security gaps. Use only in disposable test environments.

## Overview

The Hypervisor framework provides C APIs for creating and controlling hardware-facilitated virtual machines and virtual processors (VMs and vCPUs) from entitled, sandboxed, user-space processes. This framework abstracts virtual machines as processes and virtual processors as threads, enabling virtualization without kernel extensions (KEXTs).

## Platform Support

### Hardware Requirements

**Apple Silicon:**
- Requires Virtualization Extensions
- 16KB page alignment for memory operations
- Maximum 2 concurrent macOS VMs per host
- Uses Generic Interrupt Controller (GIC)

**Intel-based Mac:**
- Requires Intel VT-x with Extended Page Tables (EPT) and Unrestricted Mode
- 4KB page alignment for memory operations
- Uses Advanced Programmable Interrupt Controller (APIC)

### Runtime Detection

Check hypervisor support at runtime:
```bash
sysctl kern.hv_support
```
Returns `1` if supported, `0` if not available.

## Required Entitlements

### Core Entitlement
```xml
<key>com.apple.security.hypervisor</key>
<true/>
```
**Required for:** All Hypervisor API calls (`hv_vm_create`, `hv_vcpu_create`, etc.)

### JIT Support (Apple Silicon)
```xml
<key>com.apple.security.cs.allow-jit</key>
<true/>
```
**Required for:** Executable guest pages with MAP_JIT

### Additional Security Entitlements
```xml
<key>com.apple.security.cs.allow-unsigned-executable-memory</key>
<true/>
<key>com.apple.security.cs.disable-executable-page-protection</key>
<true/>
```

### Network Access (Bridged Mode)
```xml
<key>com.apple.vm.networking</key>
<true/>
```
**Required for:** Bridged networking via vmnet.framework
**Note:** NAT/host modes work without this entitlement

## API Architecture Differences

### Apple Silicon API

**VM Management:**
```c
// Create VM configuration
hv_vm_config_t config = hv_vm_config_create();

// Configure VM (optional)
hv_vm_config_set_ipa_size(config, ipa_size);
hv_vm_config_set_el2_enabled(config, enable_el2);

// Create VM
hv_return_t result = hv_vm_create(config);

// Destroy VM
hv_vm_destroy();
```

**vCPU Management:**
```c
// Create vCPU configuration
hv_vcpu_config_t vcpu_config = hv_vcpu_config_create();

// Create vCPU
hv_vcpu_t vcpu;
hv_vcpu_exit_t *exit_info;
hv_vcpu_create(&vcpu, &exit_info, vcpu_config);

// Run vCPU
hv_vcpu_run(vcpu);

// Destroy vCPU
hv_vcpu_destroy(vcpu);
```

**Register Access:**
```c
// General registers
hv_vcpu_get_reg(vcpu, HV_REG_X0, &value);
hv_vcpu_set_reg(vcpu, HV_REG_X0, value);

// System registers
hv_vcpu_get_sys_reg(vcpu, HV_SYS_REG_SCTLR_EL1, &value);
hv_vcpu_set_sys_reg(vcpu, HV_SYS_REG_SCTLR_EL1, value);

// SIMD/FP registers
hv_simd_fp_uchar16_t simd_value;
hv_vcpu_get_simd_fp_reg(vcpu, HV_SIMD_FP_REG_Q0, &simd_value);
hv_vcpu_set_simd_fp_reg(vcpu, HV_SIMD_FP_REG_Q0, simd_value);
```

### Intel x86_64 API

**VM Management:**
```c
// Create VM (can optionally use config like Apple Silicon)
hv_return_t result = hv_vm_create(NULL); // NULL for default config

// Destroy VM
hv_vm_destroy();
```

**vCPU Management:**
```c
// Create vCPU (same API as Apple Silicon)
hv_vcpu_t vcpu;
hv_vcpu_exit_t *exit_info;
hv_vcpu_create(&vcpu, &exit_info, NULL); // NULL for default config

// Alternative legacy API
hv_vcpuid_t vcpu_id;
hv_vcpu_create(&vcpu_id, HV_VCPU_DEFAULT);

// Run vCPU
hv_vcpu_run(vcpu);

// Run with deadline
hv_vcpu_run_until(vcpu_id, deadline);

// Destroy vCPU
hv_vcpu_destroy(vcpu);
```

**Register Access:**
```c
// x86 registers
hv_vcpu_read_register(vcpu_id, HV_X86_RAX, &value);
hv_vcpu_write_register(vcpu_id, HV_X86_RAX, value);

// MSRs
hv_vcpu_read_msr(vcpu_id, msr_index, &value);
hv_vcpu_write_msr(vcpu_id, msr_index, value);

// Floating point state
hv_vcpu_read_fpstate(vcpu_id, fp_state, size);
hv_vcpu_write_fpstate(vcpu_id, fp_state, size);
```

## Memory Management

### Memory Alignment Requirements

**Apple Silicon (AArch64):**
- Host memory: 16KB alignment
- Guest physical addresses: 16KB alignment
- Memory size: Must be multiple of 16KB

**Intel x86_64:**
- Host memory: 4KB alignment
- Guest physical addresses: 4KB alignment
- Memory size: Must be multiple of 4KB

### Memory Mapping

**Basic Memory Mapping:**
```c
// Allocate aligned host memory
size_t alignment = (target_arch == aarch64) ? 16384 : 4096;
void *host_memory = aligned_alloc(alignment, memory_size);

// Map into guest physical address space
hv_vm_map(host_memory, guest_physical_addr, memory_size, 
          HV_MEMORY_READ | HV_MEMORY_WRITE | HV_MEMORY_EXEC);

// Unmap memory
hv_vm_unmap(guest_physical_addr, memory_size);
```

**Advanced Memory Management (Apple Silicon):**
```c
// Create additional address space
hv_vm_space_t space;
hv_vm_space_create(&space);

// Map to specific address space
hv_vm_map_space(space, host_addr, guest_addr, size, flags);

// Protect memory regions
hv_vm_protect_space(space, guest_addr, size, new_flags);

// Destroy address space
hv_vm_space_destroy(space);
```

### Memory Protection Flags

```c
// Read-only memory
HV_MEMORY_READ

// Read-write memory  
HV_MEMORY_READ | HV_MEMORY_WRITE

// Executable memory
HV_MEMORY_READ | HV_MEMORY_EXEC

// Full access
HV_MEMORY_READ | HV_MEMORY_WRITE | HV_MEMORY_EXEC

// User executable (Apple Silicon)
HV_MEMORY_UEXEC
```

## VM Lifecycle

### Complete Example

```c
#include <Hypervisor/Hypervisor.h>

int create_simple_vm() {
    hv_return_t ret;
    
    // 1. Create VM
    #if defined(__aarch64__)
        hv_vm_config_t config = hv_vm_config_create();
        ret = hv_vm_create(config);
    #else
        ret = hv_vm_create(HV_VM_DEFAULT);
    #endif
    
    if (ret != HV_SUCCESS) {
        return -1;
    }
    
    // 2. Allocate and map memory
    size_t memory_size = 64 * 1024 * 1024; // 64MB
    size_t alignment = 16384; // 16KB for Apple Silicon
    
    void *host_memory = aligned_alloc(alignment, memory_size);
    if (!host_memory) {
        hv_vm_destroy();
        return -1;
    }
    
    ret = hv_vm_map(host_memory, 0x0, memory_size, 
                    HV_MEMORY_READ | HV_MEMORY_WRITE | HV_MEMORY_EXEC);
    if (ret != HV_SUCCESS) {
        free(host_memory);
        hv_vm_destroy();
        return -1;
    }
    
    // 3. Create vCPU
    hv_vcpu_t vcpu;
    hv_vcpu_exit_t *exit_info;
    
    #if defined(__aarch64__)
        hv_vcpu_config_t vcpu_config = hv_vcpu_config_create();
        ret = hv_vcpu_create(&vcpu, &exit_info, vcpu_config);
    #else
        // Intel can use same API or legacy API
        ret = hv_vcpu_create(&vcpu, &exit_info, NULL); // NULL for default
    #endif
    
    if (ret != HV_SUCCESS) {
        hv_vm_unmap(0x0, memory_size);
        free(host_memory);
        hv_vm_destroy();
        return -1;
    }
    
    // 4. Initialize vCPU state
    #if defined(__aarch64__)
        // Set initial ARM64 state
        hv_vcpu_set_reg(vcpu, HV_REG_PC, 0x1000);  // Entry point
        hv_vcpu_set_reg(vcpu, HV_REG_SP, 0x10000); // Stack pointer
    #else
        // Set initial x86_64 state (using vcpu_id from legacy API)
        hv_vcpuid_t vcpu_id = (hv_vcpuid_t)vcpu; // Cast for legacy functions
        hv_vcpu_write_register(vcpu_id, HV_X86_RIP, 0x1000);
        hv_vcpu_write_register(vcpu_id, HV_X86_RSP, 0x10000);
    #endif
    
    // 5. Run vCPU
    ret = hv_vcpu_run(vcpu);
    
    // 6. Handle exit
    if (ret == HV_SUCCESS) {
        // Process exit reason and handle accordingly
    }
    
    // 6. Cleanup
    hv_vcpu_destroy(vcpu);
    
    hv_vm_unmap(0x0, memory_size);
    free(host_memory);
    hv_vm_destroy();
    
    return 0;
}
```

## Exit Handling

### Apple Silicon Exit Types

```c
typedef struct {
    hv_exit_reason_t reason;
    union {
        struct {
            hv_gpaddr_t gpa;
            bool is_write;
            uint8_t size;
            uint64_t data;
        } memory_access;
        
        struct {
            uint32_t vector;
        } interrupt;
        
        struct {
            hv_sys_reg_t reg;
            bool is_write;
            uint64_t value;
        } sys_reg_access;
    };
} hv_vcpu_exit_t;
```

### Exit Handling Loop

```c
void vcpu_loop(hv_vcpu_t vcpu) {
    hv_vcpu_exit_t *exit_info;
    
    while (1) {
        hv_return_t ret = hv_vcpu_run(vcpu);
        
        if (ret != HV_SUCCESS) {
            break;
        }
        
        switch (exit_info->reason) {
            case HV_EXIT_REASON_MEMORY_ACCESS:
                handle_mmio_access(exit_info);
                break;
                
            case HV_EXIT_REASON_INTERRUPT:
                handle_interrupt(exit_info);
                break;
                
            case HV_EXIT_REASON_SYSTEM_REGISTER:
                handle_system_register(exit_info);
                break;
                
            case HV_EXIT_REASON_EXCEPTION:
                handle_exception(exit_info);
                break;
                
            default:
                // Unknown exit reason
                return;
        }
    }
}
```

## Error Codes

### Common Return Values

```c
typedef enum {
    HV_SUCCESS       = 0,   // Success
    HV_ERROR         = 1,   // General error
    HV_BUSY          = 2,   // Resource busy
    HV_BAD_ARGUMENT  = 3,   // Invalid argument
    HV_NO_RESOURCES  = 4,   // Insufficient resources
    HV_NO_DEVICE     = 5,   // Device not available
    HV_UNSUPPORTED   = 6,   // Unsupported operation
    HV_DENIED        = 7    // Operation denied
} hv_return_t;
```

### Error Handling

```c
const char* hv_error_string(hv_return_t error) {
    switch (error) {
        case HV_SUCCESS:      return "Success";
        case HV_ERROR:        return "General error";
        case HV_BUSY:         return "Resource busy";
        case HV_BAD_ARGUMENT: return "Invalid argument";
        case HV_NO_RESOURCES: return "Insufficient resources";
        case HV_NO_DEVICE:    return "Device not available";
        case HV_UNSUPPORTED:  return "Unsupported operation";
        case HV_DENIED:       return "Operation denied";
        default:              return "Unknown error";
    }
}
```

## Timer Management (Apple Silicon)

### Virtual Timer Configuration

```c
// Get timer mask status
bool is_masked;
hv_vcpu_get_vtimer_mask(vcpu, &is_masked);

// Mask/unmask virtual timer
hv_vcpu_set_vtimer_mask(vcpu, true);  // Mask timer
hv_vcpu_set_vtimer_mask(vcpu, false); // Unmask timer

// Get timer offset
uint64_t offset;
hv_vcpu_get_vtimer_offset(vcpu, &offset);

// Set timer offset
hv_vcpu_set_vtimer_offset(vcpu, new_offset);
```

## GIC Management (Apple Silicon)

### Generic Interrupt Controller

```c
// GIC distributor register access
hv_gic_distributor_reg_t dist_reg = HV_GIC_DIST_REG_CTLR;
uint64_t value;
hv_gic_get_distributor_reg(dist_reg, &value);
hv_gic_set_distributor_reg(dist_reg, value);

// GIC redistributor register access
hv_gic_redistributor_reg_t redist_reg = HV_GIC_REDIST_REG_CTLR;
hv_gic_get_redistributor_reg(vcpu, redist_reg, &value);
hv_gic_set_redistributor_reg(vcpu, redist_reg, value);

// Interrupt injection
hv_gic_intid_t interrupt_id = 30; // SGI interrupt
hv_gic_inject_interrupt(vcpu, interrupt_id);
```

## Nested Virtualization (Apple Silicon)

### EL2 Support

```c
// Check if EL2 is supported on the platform
bool el2_supported;
hv_vm_config_get_el2_supported(&el2_supported);

if (el2_supported) {
    // Enable EL2 in VM configuration
    hv_vm_config_set_el2_enabled(config, true);
    
    // Check if EL2 is enabled
    bool el2_enabled;
    hv_vm_config_get_el2_enabled(config, &el2_enabled);
}
```

## Performance Optimization

### Best Practices

1. **Memory Alignment**
   - Always use proper alignment (16KB for Apple Silicon, 4KB for Intel)
   - Pre-allocate memory pools to avoid runtime allocation

2. **vCPU Affinity**
   - Pin vCPU threads to specific CPU cores
   - Avoid using vCPUs on dispatch queues

3. **Exit Handling**
   - Minimize MMIO exits by batching operations
   - Use efficient exit handlers for common operations

4. **Memory Management**
   - Use large page sizes when possible
   - Minimize memory protection changes

### Performance Monitoring

```c
// Get vCPU execution time
uint64_t exec_time_ns;
hv_vcpu_get_exec_time(vcpu, &exec_time_ns);

// Intel-specific: TSC synchronization
#if defined(__x86_64__)
// Get TSC clock value
uint64_t tsc_value = hv_tsc_clock();

// Set TSC relative offset
hv_vcpu_set_tsc_relative(vcpu_id, relative_offset);

// Synchronize TSC across all vCPUs
hv_vm_sync_tsc(tsc_value);
#endif
```

## Common Issues and Solutions

### 1. vCPU Creation Fails (Error Code 1)

**Symptoms:** `hv_vcpu_create` returns `HV_ERROR`

**Causes:**
- Missing hypervisor entitlement
- VM not created before vCPU
- Memory not mapped before vCPU creation
- Invalid vCPU configuration

**Solutions:**
- Verify entitlements are properly signed
- Ensure VM creation succeeded
- Map guest memory before creating vCPUs
- Use valid vCPU configuration

### 2. Memory Mapping Fails

**Symptoms:** `hv_vm_map` returns `HV_BAD_ARGUMENT`

**Causes:**
- Incorrect memory alignment
- Invalid memory flags
- Overlapping memory regions

**Solutions:**
- Use 16KB alignment on Apple Silicon, 4KB on Intel
- Use valid memory protection flags
- Avoid overlapping mappings

### 3. Register Access Fails

**Symptoms:** Register read/write returns `HV_UNSUPPORTED`

**Causes:**
- Invalid register identifier
- Platform-specific register on wrong platform
- Register not accessible in current CPU mode

**Solutions:**
- Use platform-appropriate register constants
- Check register availability before access
- Ensure proper CPU privilege level

### 4. Exit Handling Issues

**Symptoms:** Unexpected VM exits or exit loops

**Causes:**
- Incomplete MMIO emulation
- Missing exception handlers
- Incorrect register state restoration

**Solutions:**
- Implement complete MMIO device emulation
- Handle all possible exit reasons
- Properly restore vCPU state after exits

## Debugging Tips

### 1. Enable Detailed Logging

```c
#ifdef DEBUG
#define HV_LOG(fmt, ...) printf("[HV] " fmt "\n", ##__VA_ARGS__)
#else
#define HV_LOG(fmt, ...)
#endif

hv_return_t ret = hv_vm_create(config);
HV_LOG("VM creation result: %s", hv_error_string(ret));
```

### 2. Validate System Support

```c
void check_hypervisor_support() {
    int hv_support = 0;
    size_t size = sizeof(hv_support);
    
    if (sysctlbyname("kern.hv_support", &hv_support, &size, NULL, 0) == 0) {
        printf("Hypervisor support: %s\n", hv_support ? "Yes" : "No");
    } else {
        printf("Unable to check hypervisor support\n");
    }
}
```

### 3. Memory Debugging

```c
void dump_memory_layout(void *host_addr, hv_gpaddr_t guest_addr, size_t size) {
    printf("Memory mapping:\n");
    printf("  Host:  %p - %p\n", host_addr, (char*)host_addr + size);
    printf("  Guest: 0x%llx - 0x%llx\n", guest_addr, guest_addr + size);
    printf("  Size:  %zu bytes\n", size);
    printf("  Alignment: %s\n", 
           (((uintptr_t)host_addr % 16384) == 0) ? "16KB aligned" : "Not 16KB aligned");
}
```

## I/O Notifiers (Intel Only)

### Port I/O Notification

```c
// Add I/O notifier for port access
mach_port_t notify_port;
hv_vm_add_pio_notifier(port_start, port_size, flags, notify_port, ion_flags);

// Remove I/O notifier
hv_vm_remove_pio_notifier(port_start, port_size, flags, notify_port, ion_flags);

// I/O notifier message structure
typedef struct {
    mach_msg_header_t header;
    uint16_t port;
    uint8_t direction; // 0 = read, 1 = write
    uint8_t size;
    uint32_t data;
} hv_ion_message_t;
```

### vCPU Creation Options (Intel)

```c
// Default vCPU creation
HV_VCPU_DEFAULT

// Accelerated RDPMC handling (kernel handles RDPMC exits)
HV_VCPU_ACCEL_RDPMC

// Relative TSC offset
HV_VCPU_TSC_RELATIVE
```

## Integration with vmnet.framework

### Network Setup

```c
#include <vmnet/vmnet.h>

// Create vmnet interface
vmnet_interface_t interface = vmnet_interface_create(&error);

// Configure interface for NAT mode (no special entitlements needed)
vmnet_interface_set_mode(interface, VMNET_MODE_NAT);

// For bridged mode (requires com.apple.vm.networking entitlement)
vmnet_interface_set_mode(interface, VMNET_MODE_BRIDGED);
vmnet_interface_set_bridge_name(interface, "en0");
```

## Code Signing for Development

### Entitlements File

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>com.apple.security.hypervisor</key>
    <true/>
    <key>com.apple.security.cs.allow-jit</key>
    <true/>
    <key>com.apple.security.cs.allow-unsigned-executable-memory</key>
    <true/>
    <key>com.apple.security.cs.disable-executable-page-protection</key>
    <true/>
</dict>
</plist>
```

### Ad-hoc Signing

```bash
# Sign binary with entitlements
codesign --force --sign - --entitlements entitlements.plist your_binary

# Verify entitlements
codesign -d --entitlements - your_binary
```

## References

- [Apple Hypervisor Framework Documentation](https://developer.apple.com/documentation/hypervisor)
- [Apple Code Signing Guide](https://developer.apple.com/library/archive/documentation/Security/Conceptual/CodeSigningGuide/)
- [vmnet Framework Documentation](https://developer.apple.com/documentation/vmnet)
- [System Configuration Guide](https://developer.apple.com/library/archive/documentation/MacOSX/Conceptual/BPSystemStartup/)