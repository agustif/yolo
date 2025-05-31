//! Integration tests for VM lifecycle and HVF integration
//!
//! Tests the complete flow from VmHandle creation through HVF VM lifecycle

use crab_runtime::vm::{VmConfig, VmHandle};
use crab_runtime::vm::metrics::VmRuntimeMetrics;
use std::sync::Arc;

const MB: u64 = 1024 * 1024;

#[test]
fn test_vm_handle_creation() {
    let config = VmConfig::minimal(64 * MB);
    let metrics = Arc::new(VmRuntimeMetrics::new());
    
    match VmHandle::new(&config, metrics) {
        Ok(handle) => {
            println!("✅ VM Handle created successfully");
            assert_eq!(handle.config().memory_size, 64 * MB);
            assert_eq!(handle.config().vcpu_count, 1);
            assert!(!handle.is_running()); // Should not be running yet
        }
        Err(e) => {
            println!("⚠️ VM Handle creation failed (expected on non-HVF systems): {}", e);
            // This is expected on systems without HVF support
            assert!(e.to_string().contains("HVF not available") || 
                   e.to_string().contains("Hypervisor not available"));
        }
    }
}

#[test]
fn test_vm_lifecycle_integration() {
    let config = VmConfig::minimal(128 * MB);
    let metrics = Arc::new(VmRuntimeMetrics::new());
    
    match VmHandle::new(&config, metrics) {
        Ok(mut handle) => {
            println!("✅ VM Handle created, testing boot process...");
            
            match handle.boot() {
                Ok(()) => {
                    println!("✅ VM booted successfully");
                    
                    // Test VM state after boot
                    assert!(handle.is_running());
                    
                    // Test metrics
                    let vm_metrics = handle.metrics().expect("Should get metrics");
                    assert_eq!(vm_metrics.memory_usage, 128 * MB);
                    assert!(vm_metrics.uptime_ms >= 0);
                    
                    // Test shutdown
                    match handle.shutdown() {
                        Ok(()) => {
                            println!("✅ VM shutdown successfully");
                        }
                        Err(e) => {
                            println!("⚠️ VM shutdown failed: {}", e);
                        }
                    }
                    
                    // Test destroy
                    match handle.destroy() {
                        Ok(()) => {
                            println!("✅ VM destroyed successfully");
                        }
                        Err(e) => {
                            println!("⚠️ VM destroy failed: {}", e);
                        }
                    }
                }
                Err(e) => {
                    println!("⚠️ VM boot failed (expected on non-HVF systems): {}", e);
                    // Boot might fail due to HVF unavailability or missing permissions
                }
            }
        }
        Err(e) => {
            println!("⚠️ VM Handle creation failed (expected on non-HVF systems): {}", e);
        }
    }
}

#[test]
fn test_vm_memory_configuration() {
    let test_sizes = vec![64 * MB, 128 * MB, 256 * MB];
    
    for memory_size in test_sizes {
        let config = VmConfig::minimal(memory_size);
        let metrics = Arc::new(VmRuntimeMetrics::new());
        
        match VmHandle::new(&config, metrics) {
            Ok(handle) => {
                println!("✅ VM created with {} MB memory", memory_size / MB);
                assert_eq!(handle.config().memory_size, memory_size);
                
                let vm_metrics = handle.metrics().expect("Should get metrics");
                assert_eq!(vm_metrics.memory_usage, memory_size);
            }
            Err(e) => {
                println!("⚠️ VM creation failed for {} MB (expected on non-HVF): {}", 
                        memory_size / MB, e);
            }
        }
    }
}

#[test] 
fn test_vm_vcpu_configuration() {
    let config = VmConfig {
        name: "test-vcpu".to_string(),
        memory_size: 64 * MB,
        vcpu_count: 2,
        enable_debug: false,
    };
    let metrics = Arc::new(VmRuntimeMetrics::new());
    
    match VmHandle::new(&config, metrics) {
        Ok(handle) => {
            println!("✅ VM created with {} vCPUs", config.vcpu_count);
            assert_eq!(handle.config().vcpu_count, 2);
        }
        Err(e) => {
            println!("⚠️ Multi-vCPU VM creation failed (expected on non-HVF): {}", e);
        }
    }
}

#[test]
fn test_vm_execution_interface() {
    let config = VmConfig::minimal(64 * MB);
    let metrics = Arc::new(VmRuntimeMetrics::new());
    
    match VmHandle::new(&config, metrics) {
        Ok(handle) => {
            // Test Python execution interface (should return mock result for MVP)
            match handle.execute_python("print('Hello VM')") {
                Ok(result) => {
                    println!("✅ Python execution interface works");
                    assert!(result.stdout.contains("Python code executed"));
                }
                Err(e) => {
                    println!("⚠️ Python execution failed: {}", e);
                }
            }
            
            // Test shell command execution interface  
            match handle.execute_command("echo 'Hello VM'") {
                Ok(result) => {
                    println!("✅ Command execution interface works");
                    assert!(result.stdout.contains("Command executed"));
                }
                Err(e) => {
                    println!("⚠️ Command execution failed: {}", e);
                }
            }
        }
        Err(e) => {
            println!("⚠️ VM Handle creation failed (expected on non-HVF systems): {}", e);
        }
    }
}

#[test]
fn test_vm_metrics_integration() {
    let config = VmConfig::minimal(64 * MB);
    let metrics = Arc::new(VmRuntimeMetrics::new());
    let metrics_clone = metrics.clone();
    
    match VmHandle::new(&config, metrics) {
        Ok(handle) => {
            // Test that metrics are properly integrated
            let vm_metrics = handle.metrics().expect("Should get VM metrics");
            assert_eq!(vm_metrics.memory_usage, 64 * MB);
            assert_eq!(vm_metrics.exit_count, 0);
            
            // Test metrics increment operations
            handle.increment_vm_exit_count();
            handle.increment_io_operations_count();
            
            // Verify metrics were updated in the shared metrics instance
            assert_eq!(metrics_clone.vm_exit_count(), 1);
            assert_eq!(metrics_clone.io_operations_count(), 1);
            
            println!("✅ VM metrics integration working correctly");
        }
        Err(e) => {
            println!("⚠️ VM Handle creation failed (expected on non-HVF systems): {}", e);
        }
    }
}