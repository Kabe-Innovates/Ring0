# **Project Ring0: The Next-Generation Exam Integrity Kernel**

**Codename:** Ring0 (Vigil)
**Version:** 0.1.0-alpha
**Architecture:** "The Two-Headed Beast" (Hybrid User/Kernel Security)
**Target Platform:** Linux (Arch/Wayland/Hyprland/GNOME 45+)

-----

## **1. Executive Summary**

Project Ring0 is a paradigm shift in academic integrity software. Unlike traditional Safe Exam Browsers (SEB) that operate solely in **User Space (Ring 3)**—where they are vulnerable to `root` users, kill signals, and tiling window managers—Ring0 installs a **Kernel-Level Sentinel (Ring 0)**.

**The Core Philosophy:**

> "In User Space, the Student is God. To guarantee integrity, we must revoke their divinity for the duration of the exam."

Ring0 achieves this not by fighting the student, but by **Hot-Patching the Linux Kernel** using eBPF (Extended Berkeley Packet Filter) and **Freezing** (not killing) unauthorized processes using Cgroups v2.

-----

## **2. System Architecture**

The system is composed of two distinct, interdependent processes:

### **Module A: The Sentinel (The Daemon)**

  * **Privilege:** `root` (Systemd Service)
  * **Technology:** Rust + `aya-rs` (eBPF Loader)
  * **Role:** The invisible enforcer. It loads bytecode into the kernel to control the environment.
  * **Capabilities:**
    1.  **Syscall Hooking:** Intercepts `execve` (execution) and `kill` signals.
    2.  **Packet Filtering (XDP + DNS Helper):** Drops all non-exam network traffic at the driver level. Includes a userspace DNS resolver that dynamically updates eBPF maps to handle CDN IP changes.
    3.  **The "Freeze Ray":** Uses `cgroups v2` and Systemd Slices to surgically suspend `app.slice` and `background.slice` while allowlisting critical system services (NetworkManager, PipeWire) to prevent OS instability.
    4.  **Dead Man's Switch:** A watchdog timer that automatically unloads filters and thaws processes if the UI heartbeat stops for >30 seconds.

### **Module B: The Interface (The UI)**

  * **Privilege:** `user` (The Student)
  * **Technology:** Rust + Tauri (Web Frontend)
  * **Role:** The exam experience.
  * **Capabilities:**
    1.  **Wayland Session Lock:** Uses the `ext-session-lock-v1` protocol to seize exclusive control of the Compositor (Hyprland/Sway/GNOME 45+).
    2.  **GNOME Kiosk Fallback:** For lab environments, ships a custom Wayland Session (`/usr/share/wayland-sessions/ring0.desktop`) that launches Ring0 directly without a desktop shell, eliminating the attack surface entirely.
    3.  **TPM Attestation:** Communicates with the hardware TPM chip to cryptographically prove the binary has not been tampered with.

-----

## **3. Technical Stack**

| Component | Technology | Rationale |
| :--- | :--- | :--- |
| **Language** | **Rust** (Edition 2024) | Memory safety, zero-cost abstractions, best eBPF support. |
| **Kernel Logic** | **eBPF** (via `aya`) | Allows safe kernel modification without writing risky kernel modules (LKM). |
| **Process Control** | **Cgroups v2** | Allows "Freezing" processes (`freezer.state`) instead of killing them. |
| **Networking** | **XDP** (Express Data Path) | Drops packets before they even reach the network stack. Ultra-fast. |
| **GUI Framework** | **Tauri 2.0** | Uses system WebView (lightweight) with a hardened Rust backend. |
| **Protocol** | **gRPC** (Tonic) | Secure communication between the UI (User) and Sentinel (Root). |

-----

## **4. Security Features & Threat Model**

We assume the user has `root` access and is hostile.

| Attack Vector | The Ring0 Defense | Mechanism |
| :--- | :--- | :--- |
| **The "Kill" Attack** | User runs `sudo kill -9` on the daemon. | **LSM Hook:** The Kernel intercepts `sys_kill`. If target == Ring0, return `EPERM` (Permission Denied). |
| **The "Alt-Tab" Attack** | User switches workspaces. | **Wayland Lock:** The Compositor stops rendering all other surfaces. There *is* nowhere to tab to. |
| **The "VM" Attack** | User runs exam in a Virtual Machine. | **Defense in Depth:** Combines `CPUID` leaf checks, DMI/SMBIOS vendor string analysis, and RDTSC latency timing. |
| **The "Crash" Scenario** | Daemon crashes or UI freezes, locking user out. | **Dead Man's Switch:** Sentinel requires a heartbeat from UI. If lost, it auto-thaws processes and unloads eBPF programs. |
| **The "Binary Patch"** | User modifies the binary to disable checks. | **TPM Remote Attestation:** The server verifies the hardware signature of the binary, not the software hash. |
| **The "Packet" Attack** | User tunnels traffic or uses a secondary browser. | **XDP Firewall:** The NIC driver drops all packets not destined for `exam-server.com`. |

-----

## **5. Repository Structure**

The project is organized as a Rust Workspace.

```text
Ring0/
├── Cargo.toml              # Workspace Definition
├── ring0-sentinel/         # The Root Daemon (Service)
│   ├── src/main.rs         # Loads eBPF, handles IPC
│   └── Cargo.toml
├── ring0-ebpf/             # The Kernel Code (No_Std)
│   ├── src/main.rs         # Tracepoints, XDP, LSM Hooks
│   └── Cargo.toml
├── ring0-ui/               # The Student App (Tauri)
│   ├── src-tauri/          # Rust Backend (TPM, Wayland Lock)
│   ├── src/                # Frontend (React/Svelte)
│   └── Cargo.toml
└── ring0-proto/            # Shared Library
    └── src/lib.rs          # gRPC Definitions & Types
```

-----

## **6. Development Roadmap**

### **Phase 1: The Foundation (Current Status)**

  * [x] Workspace Initialization.
  * [x] eBPF Compilation Pipeline (`bpfel-unknown-none`).
  * [x] Basic "Hello World" Kernel Tracepoint.
  * [ ] Implement `cgroup` freezing logic (Systemd Slice targeting).

### **Phase 2: The Fortress**

  * [ ] Implement **XDP Network Filter** with Userspace DNS Resolver.
  * [ ] Implement **LSM Signal Blocking** (Prevent `kill`).

### **Phase 3: The Experience**

  * [ ] Build **Tauri UI**.
  * [ ] Implement **Wayland Session Lock** (`ext-session-lock-v1`).
  * [ ] Connect UI to Sentinel via IPC.

### **Phase 4: The Integrity**

  * [ ] Implement **TPM Attestation**.
  * [ ] Add Moodle/SEB Compatibility Headers.

-----

## **7. Build Instructions**

**Prerequisites:**

  * Arch Linux (Kernel 5.8+)
  * Rust Nightly (`rustup toolchain install nightly`)
  * `bpf-linker`

**Compile & Run:**

```bash
# 1. Build Kernel Bytecode
cargo +nightly build --package ring0-ebpf --release --target=bpfel-unknown-none -Z build-std=core

# 2. Build Sentinel
cargo build --package ring0-sentinel

# 3. Deploy (Requires Root)
RUST_LOG=info sudo ./target/debug/ring0-sentinel
```

-----

**Author:** KABELAN G K
**License:** MIT
**Date:** December 2025