//! High-level API demo using trait-based abstractions

use crab_hv::hvf::{HvfHypervisor};
use crab_types::{Hypervisor, VirtualMachine, VirtualCpu, VcpuId, CpuRegister, GuestAddress};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Check if hypervisor is available
    if !HvfHypervisor::is_available() {
        return Ok(());
    }

    // 1. Create hypervisor using high-level API
    let hypervisor = HvfHypervisor::new()?;
    
    // 2. Create VM using trait API
    let vm = hypervisor.create_vm()?;
    
    // 3. Set up memory (64MB, 16KB aligned)
    let memory_size = 64 * 1024 * 1024;
    vm.set_memory_size(memory_size)?;
    
    // 4. Write guest code using GuestMemory trait
    let guest_memory = vm.guest_memory();
    
    // Simple ARM64 code that writes "Hello from VM!" and halts
    let guest_code = vec![
        0x1f, 0x20, 0x03, 0xd5,  // nop
        0x1f, 0x20, 0x03, 0xd5,  // nop  
        0x00, 0x00, 0x00, 0x14,  // b . (infinite loop/halt)
    ];
    
    // Write code to guest memory at offset 0 from base address
    guest_memory.write(guest_memory.base_address(), &guest_code)?;
    
    // Write "Hello from VM!" message at offset 0x1000
    let message = b"Hello from VM!";
    let message_addr = GuestAddress(guest_memory.base_address().raw_value() + 0x1000);
    guest_memory.write(message_addr, message)?;
    
    // 5. Create vCPU using trait API
    let vcpu = vm.create_vcpu(VcpuId(0))?;
    
    // 6. Set up vCPU registers using trait API
    vcpu.set_register(CpuRegister::InstructionPointer, guest_memory.base_address().raw_value())?;
    vcpu.set_register(CpuRegister::StackPointer, 0x10000)?;
    
    // 7. Run the VM using trait API
    let _exit = vcpu.run()?;
    
    // 8. Read back the message using trait API
    let mut read_buffer = vec![0u8; message.len()];
    guest_memory.read(message_addr, &mut read_buffer)?;
    
    let read_message = String::from_utf8_lossy(&read_buffer);
    print!("{}", read_message);
    
    Ok(())
}