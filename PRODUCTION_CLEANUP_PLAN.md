# Production Cleanup Plan: Eliminate All Stubs, TODOs, and FIXMEs

## Executive Summary

**Objective:** Transform Crab-VMM from a prototype with stubs into a production-grade micro-VMM platform
**Timeline:** 2-3 weeks of focused development
**Priority:** Critical path items first, then completeness features

## Critical Issues Found (16 TODOs, 20+ Stubs)

### 🔥 CRITICAL PATH - Week 1 (Must Fix for MVP)

#### 1. CLI Implementation Stubs 
**File:** `crab/crates/crab-cli/src/main.rs`
**Issue:** Entire VM execution logic is commented out/stubbed
**Impact:** CLI doesn't actually run VMs
**Fix:** Implement real VM creation and execution
```rust
// BEFORE: "CLI parsing complete. Runtime logic will be here."
// AFTER: Real VM instantiation using crab-runtime
```
**Effort:** 6-8 hours

#### 2. VM Execution Stubs (BLOCKING REAL USAGE)
**Files:** `crab/crates/crab-runtime/src/vm/handle.rs`
**Issues:**
- `execute_python()` returns mock results
- `execute_command()` returns mock results  
- Kernel loading disabled with TODO
**Impact:** No actual workload execution possible
**Fix:** Implement real guest OS integration and command execution
**Effort:** 12-16 hours

#### 3. Guest Memory Management
**File:** `crab/crates/crab-runtime/src/vm/handle.rs`
**Issue:** Kernel loading commented out with TODO
**Impact:** No real guest OS can be loaded
**Fix:** Implement proper ELF kernel loading and guest memory setup
**Effort:** 8-10 hours

### ⚠️ HIGH PRIORITY - Week 2 (Essential for Production)

#### 4. Interrupt Injection (Hardware Feature Missing)
**File:** `crab/crates/crab-hv/src/hvf/traits/vcpu.rs`
**Issue:** `inject_interrupt()` has TODO for ARM64 interrupt injection
**Impact:** No interrupt handling in guest
**Fix:** Implement proper HVF interrupt injection API
**Effort:** 4-6 hours

#### 5. Register Mapping Incomplete
**File:** `crab/crates/crab-hv/src/hvf/traits/vcpu.rs` 
**Issue:** `cpu_reg_to_hvf_reg()` has TODO for more register mappings
**Impact:** Limited register access in guest
**Fix:** Complete ARM64 register mapping table
**Effort:** 2-3 hours

#### 6. Metrics Implementation Stubs
**Files:** 
- `crab/crates/crab-runtime/src/vm/handle.rs`
- `crab/crates/crab-runtime/src/metrics.rs`
**Issues:** CPU usage and I/O operations return hardcoded 0
**Impact:** No real performance monitoring
**Fix:** Implement actual metrics collection
**Effort:** 4-5 hours

### 📦 MEDIUM PRIORITY - Week 2-3 (Advanced Features)

#### 7. OCI Image Support (Firecracker Parity)
**Files:** `crab/crates/crab-runtime/src/demo.rs`, `crab/crates/crab-runtime/src/vm/mod.rs`
**Issues:** Complete OCI image loading TODOs
**Impact:** No container image support
**Fix:** Implement full OCI manifest parsing and layer extraction
**Effort:** 16-20 hours

#### 8. Volume Attachment 
**File:** `crab/crates/crab-runtime/src/vm/mod.rs`
**Issue:** `attach_volume()` is stubbed
**Impact:** No persistent storage
**Fix:** Implement virtio-blk device integration
**Effort:** 6-8 hours

#### 9. Console I/O
**File:** `crab/crates/crab-runtime/src/vm/mod.rs`
**Issue:** `console_output()` returns placeholder
**Impact:** No guest interaction
**Fix:** Implement real console device communication
**Effort:** 4-6 hours

### 🧪 LOW PRIORITY - Week 3 (Testing/Quality)

#### 10. Mock Backend Removal
**Files:** Multiple files with `feature = "mock"` usage
**Issue:** Production code still references mock implementations
**Impact:** Not production-ready
**Fix:** Remove mock dependencies from production paths
**Effort:** 2-3 hours

#### 11. Error Handling Improvements
**File:** `crab/crates/crab-hv/src/hvf/mod.rs`
**Issue:** `unreachable!()` in error conversion
**Impact:** Potential panic in production
**Fix:** Replace with proper error handling
**Effort:** 1-2 hours

## Implementation Strategy

### Phase 1: Core VM Functionality (Days 1-5)
1. **Day 1-2:** Fix CLI implementation stubs
   - Implement real VM creation in `main.rs`
   - Connect CLI args to runtime API
   - Remove all commented-out logic

2. **Day 3-4:** Implement guest execution
   - Real kernel loading in `VmHandle::boot()`
   - Basic guest memory setup
   - vCPU initialization

3. **Day 5:** Command execution foundation
   - Console device setup
   - Basic I/O communication
   - Simple command execution

### Phase 2: Hardware Integration (Days 6-10)
1. **Day 6-7:** Complete register mappings
   - Full ARM64 register table
   - Proper interrupt injection
   - Hardware feature enablement

2. **Day 8-9:** Metrics implementation
   - Real CPU usage tracking
   - I/O operation counting
   - Memory usage monitoring

3. **Day 10:** Error handling cleanup
   - Remove all `unreachable!()` calls
   - Proper error propagation
   - Production error messages

### Phase 3: Advanced Features (Days 11-15)
1. **Day 11-13:** OCI image support
   - Manifest parsing
   - Layer extraction
   - Container execution

2. **Day 14:** Volume and device support
   - virtio-blk integration
   - Volume attachment
   - Device lifecycle

3. **Day 15:** Console and I/O
   - Full console implementation
   - Guest interaction
   - Output capture

## Success Criteria

### Week 1 Goals
- [ ] CLI actually runs VMs (no more stubs)
- [ ] Basic guest kernel loading works
- [ ] Simple workload execution (even if limited)
- [ ] No malloc errors or crashes

### Week 2 Goals  
- [ ] Complete register and interrupt support
- [ ] Real metrics collection
- [ ] Volume attachment working
- [ ] Console I/O functional

### Week 3 Goals
- [ ] OCI image loading and execution
- [ ] Production error handling
- [ ] No TODOs, FIXMEs, or stubs remaining
- [ ] Full Firecracker feature parity

## Validation Tests

### Critical Path Validation
```bash
# Must work after Week 1
./target/release/crab run --kernel vmlinux --initrd initrd.img --rootfs alpine.img --mem 512M --cpus 1

# Must work after Week 2  
echo 'print("Hello from VM!")' | ./target/release/crab exec python3

# Must work after Week 3
./target/release/crab run --image alpine:latest --cmd "echo 'Container in VM'"
```

### Performance Validation
- VM boot time <100ms
- Memory overhead <30MB
- CPU overhead <2%
- No memory leaks over 24 hours

## Risk Mitigation

### High Risk Items
1. **Guest OS Integration Complexity**
   - Mitigation: Start with minimal Linux kernel, add features incrementally
   - Fallback: Use working clean_hello_vm pattern as reference

2. **OCI Image Complexity** 
   - Mitigation: Implement basic Docker Hub pulling first
   - Fallback: Focus on pre-built rootfs images

3. **Interrupt/Hardware Issues**
   - Mitigation: Use Apple's official HVF documentation
   - Fallback: Minimal interrupt support for basic functionality

### Quality Gates
- Zero TODOs, FIXMEs, or stubs in main branch
- All error paths have proper handling (no unreachable!/panic!)
- Integration tests pass for all major features
- Performance benchmarks meet targets

This plan transforms Crab-VMM from a prototype into a production-grade micro-VMM platform comparable to Firecracker, with real VM execution, container support, and robust error handling.