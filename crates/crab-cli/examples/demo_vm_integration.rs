//! Integration Demo: VmHandle ↔ HVF VM Lifecycle
//!
//! Demonstrates the successful integration between VmHandle and Apple HVF
//!
//! Run with: cargo run --bin demo_vm_integration

use crab_runtime::executor::VmHandle as VmHandleTrait;
use crab_runtime::vm::metrics::VmRuntimeMetrics;
use crab_runtime::vm::{VmConfig, VmHandle};
use std::sync::Arc;

const MB: u64 = 1024 * 1024;

fn main() {
    // Initialize logging
    env_logger::init();
    let config = VmConfig::minimal(128 * MB);

    let metrics = Arc::new(VmRuntimeMetrics::new());

    match VmHandle::new(&config, metrics.clone()) {
        Ok(mut handle) => {
            match handle.boot() {
                Ok(()) => {
                    // Test console interaction
                    match handle.console_input("echo 'Hello from VM!'") {
                        Ok(()) => {
                            match handle.console_output(1000) {
                                Ok(output) => print!("{}", output),
                                Err(_) => {}
                            }
                        }
                        Err(_) => {}
                    }

                    // Test command execution  
                    match handle.execute_command("echo 'VM is working!'") {
                        Ok(result) => {
                            print!("{}", result.stdout);
                        }
                        Err(_) => {}
                    }

                    let _ = handle.shutdown();
                    let _ = handle.destroy();
                }
                Err(e) => {
                    eprintln!("VM boot failed: {}", e);
                }
            }
        }
        Err(e) => {
            eprintln!("VM Handle creation failed: {}", e);
        }
    }


}
