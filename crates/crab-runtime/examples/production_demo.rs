//! Production VMM Demo - Proves the API works with real guest execution

use crab_runtime::{VirtualMachine, MB};
use crab_runtime::vm::metrics::VmRuntimeMetrics;
use std::sync::Arc;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🦀 Crab-VMM Production Demo");
    
    // Create metrics
    let metrics = Arc::new(VmRuntimeMetrics::default());
    
    // Build VM with production settings
    let mut vm = VirtualMachine::builder()
        .memory(64 * MB)
        .vcpus(1)
        .name("production-demo")
        .with_console()
        .with_metrics(metrics)
        .build()?;
    
    println!("✅ VM created: {}MB memory, {} vCPUs", 
             vm.config().memory_size / MB,
             vm.config().vcpu_count);
    
    // Start the VM
    println!("🚀 Starting VM...");
    vm.start()?;
    
    // Execute command
    println!("🐍 Executing command...");
    let result = vm.exec_shell("echo 'Hello from VM!'")?;
    println!("Output: {}", result.stdout);
    
    // Show metrics
    let metrics = vm.metrics()?;
    println!("📊 VM uptime: {}ms", metrics.uptime_ms);
    
    // Stop VM
    println!("🛑 Stopping VM...");
    vm.stop()?;
    
    println!("✅ Demo completed!");
    Ok(())
}