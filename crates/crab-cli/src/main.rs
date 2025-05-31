#!/usr/bin/env rustw

use anyhow::Result;
use clap::Parser;
use log::info;
use std::env;
use std::path::PathBuf;


// Import VM runtime components
use crab_runtime::VirtualMachine;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None, after_help = "⚠️ This software is experimental – not production-ready.")]
struct Args {
    /// Suppress experimental warning banner
    #[arg(long)]
    quiet: bool,
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Parser, Debug)]
struct RunArgs {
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
}

#[derive(Parser, Debug)]
enum Commands {
    /// Run the micro-VM
    Run(RunArgs),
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
    info!("⚠️  YOLO/Crab-VMM is EXPERIMENTAL – not production-ready.");
    let args = Args::parse();

    if !args.quiet && env::var_os("YOLO_NO_WARN").is_none() {
        eprintln!("⚠️  YOLO/Crab-VMM is EXPERIMENTAL – not production-ready.");
    }

    match args.command {
        Some(Commands::Run(run_args)) => {
            info!("Starting VM with args: {:?}", run_args);

            // Parse memory size
            let mem_size_bytes = parse_mem_size(&run_args.mem)?;
            info!("Memory size: {} bytes", mem_size_bytes);

            // Create VM using high-level builder API
            let mut vm = VirtualMachine::builder()
                .memory(mem_size_bytes)
                .vcpus(run_args.cpus)
                .name("crab-vm")
                .kernel(&run_args.kernel)
                .initrd(&run_args.initrd)
                .rootfs(&run_args.rootfs)
                .with_console()
                .build()?;

            info!("VM created successfully");

            // Start the VM
            match vm.start() {
                Ok(()) => {
                    info!("VM started successfully");
                    
                    // VM is now running - demonstrate basic functionality
                    println!("VM is running. Testing basic commands...");
                    
                    // Test shell command execution
                    match vm.exec(&["echo", "Hello from Crab-VMM!"]) {
                        Ok(result) => {
                            println!("Command output: {}", result.stdout);
                        }
                        Err(e) => {
                            info!("Command execution not yet implemented: {}", e);
                        }
                    }
                    
                    println!("VM demonstration complete. Stopping VM...");
                    
                    // Clean shutdown
                    if let Err(e) = vm.stop() {
                        eprintln!("Warning: VM stop error: {}", e);
                    }
                    
                    info!("VM stopped successfully");
                }
                Err(e) => {
                    eprintln!("VM start failed: {}", e);
                    return Err(anyhow::anyhow!("Failed to start VM: {}", e));
                }
            }
        }
        None => {
            // Show help when no command provided
            Args::parse_from(&["crab", "--help"]);
        }
    }
    Ok(())
}
