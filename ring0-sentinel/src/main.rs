use clap::Parser;
use log::{info, warn};
use aya::{Bpf, programs::TracePoint};

#[derive(Parser, Debug)]
#[clap(author, version, about, long_about = None)]
struct Args {}

#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    env_logger::init();
    let _args = Args::parse();

    info!("Ring0 Sentinel starting...");

    // 1. Load the eBPF Bytecode
    // We embed the compiled eBPF program directly into the binary.
    // Note: This requires `make build-ebpf` to be run first.
    let ebpf_data = include_bytes!("../../target/bpfel-unknown-none/release/ring0-ebpf");
    
    // 1. Load the eBPF Bytecode
    // We embed the compiled eBPF program directly into the binary.
    // Note: This requires `make build-ebpf` to be run first.
    let ebpf_data = include_bytes!("../../target/bpfel-unknown-none/release/ring0-ebpf");
    
    info!("Loading eBPF bytecode ({} bytes)...", ebpf_data.len());
    
    // Copy to a vector to ensure alignment and avoid parsing issues
    let mut bpf = Bpf::load(&ebpf_data.to_vec())?;
    
    info!("eBPF loaded successfully!");

    // Attach the tracepoint
    let program: &mut TracePoint = bpf.program_mut("ring0_trace_exec").unwrap().try_into()?;
    program.load()?;
    program.attach("syscalls", "sys_enter_execve")?;
    
    info!("Ring0 is watching! (Attached to sys_enter_execve)");

    // Keep the process alive
    warn!("Press Ctrl+C to exit...");
    tokio::signal::ctrl_c().await?;
    info!("Exiting...");

    Ok(())
}
