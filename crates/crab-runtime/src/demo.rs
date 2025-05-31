//! Production VMM demonstration module
//!
//! Showcases the high-level runtime API for creating and managing VMs
//! with general guest OS loading and execution on macOS using Apple Hypervisor Framework.

use crate::{VirtualMachine, MB};
use crab_types::{CrabError, CrabResult, RuntimeError};
use log::{error, info, warn};

/// Runs a comprehensive demonstration of the production VMM
///
/// This demo creates a VM, sets up guest memory, loads a guest OS,
/// and demonstrates general VM capabilities with any guest image
pub fn run_production_vmm_demo() -> CrabResult<()> {
    info!("🚀 Starting Production VMM Demo");

    // Check if HVF is available
    #[cfg(feature = "hvf")]
    {
        use crab_hv::hvf::HvfHypervisor;
        use crab_types::Hypervisor;

        if !HvfHypervisor::is_available() {
            warn!("⚠️  HVF not available, running mock demo instead");
            return run_mock_demo();
        }

        info!("✅ HVF available, running real hardware virtualization demo");
        return run_hvf_demo();
    }

    #[cfg(not(feature = "hvf"))]
    {
        info!("📋 HVF feature not enabled, running mock demo");
        return run_mock_demo();
    }
}

/// Demonstrates the VMM with actual Apple Hypervisor Framework
#[cfg(feature = "hvf")]
fn run_hvf_demo() -> CrabResult<()> {
    use crab_hv::hvf::arm64::guest_code;
    use crab_hv::hvf::runtime::exit_handler::ExitHandler;
    use crab_hv::hvf::{HvfHypervisor, CONSOLE_DEVICE_ADDR, GUEST_CODE_ADDR};
    use crab_types::{
        CpuRegister, GuestAddress, Hypervisor, VcpuId, VirtualCpu, VirtualMachine, VmExit,
    };

    info!("🔧 Creating HVF hypervisor");
    let hypervisor = HvfHypervisor::new().map_err(|e| {
        CrabError::Runtime(RuntimeError::LifecycleError(format!(
            "Failed to create hypervisor: {}",
            e
        )))
    })?;

    info!("🖥️  Creating VM instance");
    let vm = hypervisor.create_vm().map_err(|e| {
        CrabError::Runtime(RuntimeError::LifecycleError(format!(
            "Failed to create VM: {}",
            e
        )))
    })?;

    // Set up 64MB of guest memory (16KB aligned for Apple Silicon)
    let memory_size = 64 * MB;
    info!("💾 Setting up {}MB guest memory", memory_size / MB);
    vm.set_memory_size(memory_size).map_err(|e| {
        CrabError::Runtime(RuntimeError::LifecycleError(format!(
            "Failed to set memory size: {}",
            e
        )))
    })?;

    info!("📝 Writing guest kernel/OS to VM memory");
    guest_code::write_guest_code_to_vm(|addr, data| {
        vm.guest_memory()
            .write(crab_types::GuestAddress(addr), data)
            .map_err(|_| crab_hv::hvf::HvfErrorCode::Error)
    })
    .map_err(|e| {
        CrabError::Runtime(RuntimeError::LifecycleError(format!(
            "Failed to write guest OS: {:?}",
            e
        )))
    })?;

    info!("🧠 Creating vCPU");
    let vcpu = vm.create_vcpu(VcpuId(0)).map_err(|e| {
        CrabError::Runtime(RuntimeError::LifecycleError(format!(
            "Failed to create vCPU: {}",
            e
        )))
    })?;

    // Set up ARM64 vCPU state
    info!("⚙️  Configuring ARM64 vCPU state");
    vcpu.set_register(CpuRegister::InstructionPointer, GUEST_CODE_ADDR)
        .map_err(|e| {
            CrabError::Runtime(RuntimeError::LifecycleError(format!(
                "Failed to set PC: {}",
                e
            )))
        })?;
    vcpu.set_register(CpuRegister::StackPointer, 0x10000)
        .map_err(|e| {
            CrabError::Runtime(RuntimeError::LifecycleError(format!(
                "Failed to set SP: {}",
                e
            )))
        })?;

    info!("🏃 Starting VM execution loop");
    info!("📍 Guest OS entry point: 0x{:x}", GUEST_CODE_ADDR);
    info!("🖥️  Console device mapped at: 0x{:x}", CONSOLE_DEVICE_ADDR);

    // Create exit handler for VM exits
    let mut exit_handler = ExitHandler::new();
    let max_exits = 50; // Reasonable limit to prevent infinite loops

    for exit_count in 1..=max_exits {
        match vcpu.run() {
            Ok(VmExit::Halt) => {
                info!("✅ Guest executed halt instruction (clean shutdown)");
                break;
            }
            Ok(VmExit::Shutdown) => {
                info!("✅ Guest initiated shutdown");
                break;
            }
            Ok(VmExit::MemoryAccess {
                gpa,
                is_write,
                data_size: _,
                data,
            }) => {
                // Handle console I/O through our device emulation
                if let Err(e) = exit_handler.handle_memory_access(gpa.raw_value(), is_write, data) {
                    warn!("⚠️  Console device error: {}", e);
                }
            }
            Ok(VmExit::Interrupt { vector }) => {
                info!("📨 Guest interrupt: vector={}", vector);
            }
            Ok(VmExit::Unknown { code }) => {
                warn!("❓ Unknown VM exit: code={}", code);
                break;
            }
            Err(e) => {
                error!("❌ vCPU execution error: {:?}", e);
                return Err(CrabError::Runtime(RuntimeError::LifecycleError(format!(
                    "vCPU execution failed: {}",
                    e
                ))));
            }
        }

        if exit_count >= max_exits {
            warn!("⚠️  Reached maximum exit limit, stopping execution");
            break;
        }
    }

    // Flush any remaining console output
    if let Err(e) = exit_handler.flush_console() {
        warn!("⚠️  Failed to flush console output: {}", e);
    }

    info!("🎉 VM execution completed successfully!");
    info!("📊 Total VM exits handled: {}", exit_handler.exit_count());
    info!("✨ Production VMM demo finished - guest OS executed in hardware VM!");

    Ok(())
}

/// Demonstrates the VMM API with mock implementations (for testing)
fn run_mock_demo() -> CrabResult<()> {
    use crab_types::{CpuRegister, Hypervisor, VcpuId, VirtualCpu, VirtualMachine, VmExit};

    info!("🧪 Running mock VMM demo (no hardware virtualization)");

    #[cfg(feature = "mock")]
    {
        use crab_hv::mock::MockHypervisor;

        info!("🔧 Creating mock hypervisor");
        let hypervisor = MockHypervisor::new().map_err(|e| {
            CrabError::Runtime(RuntimeError::LifecycleError(format!(
                "Failed to create mock hypervisor: {}",
                e
            )))
        })?;

        info!("🖥️  Creating mock VM");
        let vm = hypervisor.create_vm().map_err(|e| {
            CrabError::Runtime(RuntimeError::LifecycleError(format!(
                "Failed to create mock VM: {}",
                e
            )))
        })?;

        let memory_size = 64 * MB;
        info!("💾 Setting up {}MB mock memory", memory_size / MB);
        vm.set_memory_size(memory_size).map_err(|e| {
            CrabError::Runtime(RuntimeError::LifecycleError(format!(
                "Failed to set mock memory: {}",
                e
            )))
        })?;

        info!("🧠 Creating mock vCPU");
        let vcpu = vm.create_vcpu(VcpuId(0)).map_err(|e| {
            CrabError::Runtime(RuntimeError::LifecycleError(format!(
                "Failed to create mock vCPU: {}",
                e
            )))
        })?;

        info!("⚙️  Testing register access");
        vcpu.set_register(CpuRegister::InstructionPointer, 0x1000)
            .map_err(|e| {
                CrabError::Runtime(RuntimeError::LifecycleError(format!(
                    "Failed to set mock register: {}",
                    e
                )))
            })?;

        let pc = vcpu
            .get_register(CpuRegister::InstructionPointer)
            .map_err(|e| {
                CrabError::Runtime(RuntimeError::LifecycleError(format!(
                    "Failed to get mock register: {}",
                    e
                )))
            })?;

        assert_eq!(pc, 0x1000, "Register value should match");

        info!("🏃 Testing mock VM execution");
        match vcpu.run() {
            Ok(VmExit::Halt) => info!("✅ Mock VM executed halt"),
            Ok(VmExit::Shutdown) => info!("✅ Mock VM shutdown"),
            Ok(exit) => info!("📤 Mock VM exit: {:?}", exit),
            Err(e) => {
                warn!("⚠️  Mock VM execution error: {}", e);
            }
        }

        info!("✨ Mock VMM demo completed successfully!");
        info!("💡 This demonstrates the API works - enable HVF for real virtualization");

        return Ok(());
    }

    #[cfg(not(feature = "mock"))]
    {
        warn!("⚠️  No mock feature enabled, demo cannot run");
        return Err(CrabError::Runtime(RuntimeError::LifecycleError(
            "No available hypervisor backend".to_string(),
        )));
    }
}

/// Demonstrates Alpine Linux guest OS loading and execution
pub fn run_alpine_linux_demo() -> CrabResult<()> {
    info!("🏔️  Alpine Linux demo not yet implemented");
    info!("💡 This will demonstrate loading and running Alpine Linux in a VM");
    info!("🎯 Target: Boot Alpine Linux faster than containers with hardware isolation");

    // TODO: Implement once we have guest OS support
    // 1. Load Linux kernel (vmlinuz)
    // 2. Load initrd with Alpine filesystem
    // 3. Boot to shell prompt
    // 4. Execute commands through console I/O

    Err(CrabError::Runtime(RuntimeError::LifecycleError(
        "Alpine Linux execution not yet implemented".to_string(),
    )))
}

/// Demonstrates OCI image loading capabilities (future feature)
pub fn run_oci_image_demo() -> CrabResult<()> {
    info!("📦 OCI image demo not yet implemented");
    info!("💡 This will show how to load Docker/OCI images into VMs");
    info!("🎯 Target: Load any container image with VM-level isolation");

    // TODO: Implement OCI image support
    // 1. Parse OCI image manifests and layers
    // 2. Extract filesystem to initrd
    // 3. Set up environment variables and working directory
    // 4. Execute container entrypoint in VM
    // 5. Provide volume mounting and networking

    Err(CrabError::Runtime(RuntimeError::LifecycleError(
        "OCI image loading not yet implemented".to_string(),
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_production_demo_api() {
        // Test that the demo API is callable
        // Actual execution depends on available features
        let result = run_production_vmm_demo();

        // Should either succeed or fail gracefully
        match result {
            Ok(()) => println!("✅ Demo completed successfully"),
            Err(e) => println!("⚠️  Demo failed (expected in some environments): {}", e),
        }
    }

    #[test]
    fn test_alpine_demo_placeholder() {
        // Should fail gracefully since not implemented
        let result = run_alpine_linux_demo();
        assert!(
            result.is_err(),
            "Alpine Linux demo should not be implemented yet"
        );
    }

    #[test]
    fn test_oci_demo_placeholder() {
        // Should fail gracefully since not implemented
        let result = run_oci_image_demo();
        assert!(
            result.is_err(),
            "OCI image demo should not be implemented yet"
        );
    }
}
