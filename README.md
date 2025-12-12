# Project Ring0

**The Next-Generation Exam Integrity Kernel**

Ring0 is a hybrid User/Kernel space exam integrity solution for Linux. It uses eBPF and Cgroups v2 to secure the exam environment without the instability of traditional methods.

## Architecture

*   **Sentinel (Ring 0):** A root daemon that uses eBPF for network filtering and Cgroups v2 for freezing unauthorized processes.
*   **UI (Ring 3):** A Tauri-based frontend that enforces Wayland Session Locks.

## Prerequisites

*   Linux (Kernel 5.8+)
*   Rust Nightly
*   `bpf-linker`

## Build & Run

```bash
# Build everything
make build

# Run the Sentinel (requires sudo)
make run
```

## License

MIT
