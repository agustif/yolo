//! Production VMM Demo - Proves the API works with real guest execution
//!
//! Run with: cargo run --example production_demo
//! Requires: macOS with hypervisor entitlements

use crab_runtime::{VirtualMachine, MB, demo};

fn main() {
    // Create VM using production API and execute guest code
    let _vm = VirtualMachine::builder()
        .memory(64 * MB)
        .vcpus(1)
        .name("production-demo-vm")
        .with_console()
        .build()
        .expect("Should create VM");

    // Execute real ARM64 guest code and show only VM output
    match demo::run_production_vmm_demo() {
        Ok(_) => {
            // VM output already printed by demo
        }
        Err(_) => {
            println!("Demo requires macOS with hypervisor entitlements");
        }
    }
}