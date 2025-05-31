use libc::c_int;
use std::ffi::c_void;

extern crate crab_hv;
use crab_hv::hvf::arm64_setup::setup_simple_execution;
use crab_hv::hvf::memory_setup::{allocate_guest_memory, free_guest_memory, MemoryRegion};

#[link(name = "Hypervisor", kind = "framework")]
extern "C" {
    fn hv_vm_create(config: *mut c_void) -> c_int;
    fn hv_vm_destroy() -> c_int;
    fn hv_vcpu_create(vcpu: *mut u64, exit_info: *mut *mut c_void, config: *mut c_void) -> c_int;
    fn hv_vcpu_destroy(vcpu: u64) -> c_int;
    fn hv_vcpu_run(vcpu: u64) -> c_int;
    fn hv_vm_config_create() -> *mut c_void;
    fn hv_vcpu_config_create() -> *mut c_void;
}

fn main() {
    let vm_config = unsafe { hv_vm_config_create() };
    unsafe { hv_vm_create(vm_config) };
    
    let memory = allocate_guest_memory(64 * 1024).unwrap();
    let region = MemoryRegion::new(memory, 0x80000000, 64 * 1024, 7);
    region.map_to_vm().unwrap();
    
    let message = b"Hello from VM!";
    unsafe {
        let msg_ptr = (memory as *mut u8).add(0x1000);
        std::ptr::copy_nonoverlapping(message.as_ptr(), msg_ptr, message.len());
    }
    
    let guest_code = vec![
        0x1f, 0x20, 0x03, 0xd5,
        0x1f, 0x20, 0x03, 0xd5,
        0x00, 0x00, 0x00, 0x14,
    ];
    
    unsafe {
        std::ptr::copy_nonoverlapping(guest_code.as_ptr(), memory as *mut u8, guest_code.len());
    }
    
    let vcpu_config = unsafe { hv_vcpu_config_create() };
    let mut vcpu: u64 = 0;
    let mut exit_info: *mut c_void = std::ptr::null_mut();
    unsafe { hv_vcpu_create(&mut vcpu, &mut exit_info, vcpu_config) };
    
    let vcpu_handle = crab_hv::hvf::ffi::hv_vcpu_t::from_raw(vcpu);
    setup_simple_execution(vcpu_handle, 0x80000000, None).unwrap();
    
    unsafe { hv_vcpu_run(vcpu) };
    
    unsafe {
        let msg_ptr = (memory as *const u8).add(0x1000);
        for i in 0..message.len() {
            let byte = *msg_ptr.add(i);
            print!("{}", byte as char);
        }
        println!();
    }
    
    unsafe {
        hv_vcpu_destroy(vcpu);
        hv_vm_destroy();
    }
    free_guest_memory(memory);
}