#![no_std]
#![no_main]

use aya_ebpf::{
    macros::tracepoint,
    programs::TracePointContext,
    helpers::bpf_printk,
};

#[tracepoint]
pub fn ring0_trace_exec(ctx: TracePointContext) -> u32 {
    match try_ring0_trace_exec(ctx) {
        Ok(ret) => ret,
        Err(ret) => ret,
    }
}

fn try_ring0_trace_exec(_ctx: TracePointContext) -> Result<u32, u32> {
    // Use raw bpf_printk for reliable debugging
    // This writes to /sys/kernel/debug/tracing/trace_pipe
    unsafe {
        bpf_printk!(b"Ring0: Process Started\0");
    }
    Ok(0)
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    unsafe { core::hint::unreachable_unchecked() }
}
