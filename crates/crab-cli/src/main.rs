#!/usr/bin/env rustw

use anyhow::Result;
use clap::Parser;
use log::error;
use std::path::PathBuf;

// These modules will now be dependencies from other crates
// mod hypervisor;
// mod guest_mem;
// mod loader;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Path to the kernel image
    #[arg(long)]
    kernel: PathBuf,

    /// Path to the initrd image
    #[arg(long)]
    initrd: PathBuf,

    /// Path to the root filesystem image
    #[arg(long)]
    rootfs: PathBuf,

    /// Amount of memory for the VM (e.g., 512M)
    #[arg(long)]
    mem: String,

    /// Number of vCPUs for the VM
    #[arg(long)]
    cpus: u32,

    // Add a subcommand for 'run' based on the example
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Parser, Debug)]
enum Commands {
    /// Run the micro-VM
    Run(Args),
}

fn parse_mem_size(mem_size_str: &str) -> Result<u64> {
    let (size, unit) = mem_size_str.split_at(mem_size_str.len() - 1);
    let size_val: u64 = size.parse()?;
    match unit.to_uppercase().as_str() {
        "M" => Ok(size_val * 1024 * 1024),
        "G" => Ok(size_val * 1024 * 1024 * 1024),
        _ => Err(anyhow::anyhow!("Invalid memory unit. Use M or G.")),
    }
}

fn main() -> Result<()> {
    env_logger::init();
    let args = Args::parse();

    match args.command {
        Some(Commands::Run(run_args)) => {
            println!("Parsed arguments: {:?}", run_args);

            // This logic will be moved to crab-runtime
            /*
            let mem_size_bytes = parse_mem_size(&run_args.mem)?;
            println!("Memory size: {} bytes", mem_size_bytes);

            // Create guest memory
            let guest_mem = guest_mem::create_guest_memory(mem_size_bytes)?;
            println!("Created guest memory.");

            // Load kernel
            let kernel_entry = loader::load_linux_kernel(&guest_mem, &run_args.kernel)?;
            println!("Loaded kernel. Entry point: {:#x}", kernel_entry);

            // Create VM and vCPU
            match hypervisor::create_vm_and_vcpu(mem_size_bytes, kernel_entry) {
                Ok((_vm, _vcpu0)) => {
                    println!("Successfully created VM and vCPU.");
                    // TODO: Implement the rest of the VM boot sequence
                }
                Err(e) => {
                    error!("Failed to create VM or vCPU: {}", e);
                    return Err(e);
                }
            }
            */
             println!("CLI parsing complete. Runtime logic will be here.");
        }
        None => {
            // Handle the case where no subcommand is provided, perhaps show help
            println!("No command provided. Use 'run'.");
            // You might want to print the help message here
            // Args::parse(); // This would print help and exit
        }
    }
    Ok(())
} 