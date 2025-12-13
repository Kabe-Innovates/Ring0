# MASTERY.md — Ring0 Source of Truth

> **Last Updated:** December 2025
> **Version:** 0.1.0-alpha
> **Maintainer:** KABELAN G K

---

## 1. Current State

This section tracks implemented features versus the planned architecture.

### Implemented (✅)

| Module            | Feature                           | Status      |
| :---------------- | :-------------------------------- | :---------- |
| **Workspace**     | Rust Workspace Initialization     | ✅ Complete |
| **ring0-ebpf**    | eBPF Compilation Pipeline         | ✅ Complete |
| **ring0-ebpf**    | Basic Tracepoint Hook             | ✅ Complete |
| **ring0-sentinel**| Tokio Runtime + CLI Skeleton      | ✅ Complete |
| **ring0-proto**   | Shared `Heartbeat` Type (Serde)   | ✅ Complete |
| **ring0-ui**      | Placeholder Binary                | ✅ Complete |
| **Build System**  | Makefile for eBPF + Userspace     | ✅ Complete |

### Not Yet Implemented (🔲)

| Module            | Feature                                   | Priority |
| :---------------- | :---------------------------------------- | :------- |
| **ring0-sentinel**| eBPF Bytecode Loading (Aya `Bpf::load`)   | P0       |
| **ring0-sentinel**| Cgroups v2 Freeze Logic (Systemd Slices)  | P0       |
| **ring0-sentinel**| Dead Man's Switch (Heartbeat Watchdog)    | P0       |
| **ring0-ebpf**    | XDP Network Filter Program                | P1       |
| **ring0-ebpf**    | LSM Hook for `sys_kill` Blocking          | P1       |
| **ring0-sentinel**| Userspace DNS Resolver + eBPF Map Sync    | P1       |
| **ring0-ui**      | Tauri Application Initialization          | P2       |
| **ring0-ui**      | Wayland `ext-session-lock-v1` Integration | P2       |
| **ring0-ui**      | gRPC IPC to Sentinel                      | P2       |
| **ring0-ui**      | TPM Attestation Client                    | P3       |

---

## 2. Architecture

### 2.1 High-Level Design

Ring0 follows a **"Two-Headed Beast"** architecture:

```
┌─────────────────────────────────────────────────────────────────┐
│                         User Space (Ring 3)                     │
│  ┌──────────────────┐          ┌──────────────────────────────┐ │
│  │   ring0-ui       │◄──gRPC──►│      ring0-sentinel          │ │
│  │   (Tauri App)    │          │      (Root Daemon)           │ │
│  │   - Wayland Lock │          │      - Loads eBPF            │ │
│  │   - TPM Client   │          │      - Manages Cgroups       │ │
│  └──────────────────┘          │      - DNS Resolver          │ │
│                                └───────────┬──────────────────┘ │
├────────────────────────────────────────────┼────────────────────┤
│                         Kernel Space (Ring 0)                   │
│                                            │                    │
│                                ┌───────────▼──────────────┐     │
│                                │      ring0-ebpf          │     │
│                                │      (eBPF Programs)     │     │
│                                │      - XDP Filter        │     │
│                                │      - LSM Hooks         │     │
│                                │      - Tracepoints       │     │
│                                └──────────────────────────┘     │
└─────────────────────────────────────────────────────────────────┘
```

### 2.2 Design Patterns

| Pattern                 | Application                                                                 |
| :---------------------- | :-------------------------------------------------------------------------- |
| **Workspace Crates**    | Monorepo with distinct crates for separation of concerns.                   |
| **Result/Error Types**  | All fallible functions return `Result<T, E>` using `anyhow` or `thiserror`. |
| **Async Runtime**       | `tokio` for all async I/O in userspace.                                     |
| **eBPF Maps**           | Kernel/Userspace communication via shared eBPF Maps (HashMap, LPM Trie).    |
| **Heartbeat Protocol**  | UI sends periodic "alive" signals; Sentinel uses watchdog to detect crash.  |

### 2.3 Technology Stack

| Layer         | Technology          | Version     |
| :------------ | :------------------ | :---------- |
| Language      | Rust                | Edition 2021 / Nightly |
| Kernel eBPF   | `aya-ebpf`          | 0.1.1       |
| Userspace eBPF| `aya`               | 0.13.1      |
| Async Runtime | `tokio`             | 1.x         |
| CLI           | `clap`              | 4.x         |
| Logging       | `env_logger` + `log`| 0.10 / 0.4  |
| Serialization | `serde` + `serde_json` | 1.x      |
| IPC (Planned) | `tonic` (gRPC)      | 0.12.x      |
| GUI (Planned) | Tauri               | 2.x         |

---

## 3. Roadmap to "Next Level"

### Estimated Timeline (15-min Daily Sprints)

> **Note:** Based on a consistent 15-minute daily coding session.
> **Total Estimated Duration:** ~6 Months

| Phase | Focus | Est. Sessions | Est. Duration |
| :--- | :--- | :--- | :--- |
| **Phase 1** | Core Kernel Integration | 28 Sessions | ~1 Month |
| **Phase 2** | Network Fortress | 40 Sessions | ~1.5 Months |
| **Phase 3** | User Experience | 50 Sessions | ~2 Months |
| **Phase 4** | Integrity & Trust | 40 Sessions | ~1.5 Months |

### Phase 1: Core Kernel Integration (P0) — *Target: Month 1*

**Goal:** The Sentinel can load eBPF, freeze processes, and survive crashes.

- [x] **1.1** Implement `Bpf::load()` in `ring0-sentinel` to load the compiled eBPF bytecode.
- [ ] **1.2** Attach the tracepoint program to a syscall (e.g., `sys_enter_execve`).
- [ ] **1.3** Implement Cgroups v2 Freezer:
    - Write functions to read/write `/sys/fs/cgroup/<slice>/cgroup.freeze`.
    - Target `app.slice` and `background.slice`.
    - Allowlist the `ring0-sentinel.service` PID.
- [ ] **1.4** Implement Dead Man's Switch:
    - Spawn a watchdog `tokio::task` that expects a heartbeat every 10 seconds.
    - On timeout (30s), call `thaw_all()` and `unload_bpf()`.

### Phase 2: Network Fortress (P1) — *Target: Week 3-4*

**Goal:** Block all network traffic except to whitelisted domains.

- [ ] **2.1** Write an XDP program in `ring0-ebpf` that reads from a `HashMap<u32, u8>` (IP -> Allow).
- [ ] **2.2** Implement DNS snooping in `ring0-sentinel`:
    - Resolve `exam-server.com` to IPs.
    - Populate the eBPF map with the results.
- [ ] **2.3** Attach XDP program to the primary NIC interface.
- [ ] **2.4** Implement LSM hook for `sys_kill`:
    - Deny `SIGKILL` / `SIGTERM` to the Sentinel's PID.

### Phase 3: User Experience (P2) — *Target: Week 5-7*

**Goal:** Build a polished, lockdown-capable UI.

- [ ] **3.1** Initialize Tauri 2.0 project in `ring0-ui`.
- [ ] **3.2** Implement Wayland Session Lock:
    - Use `wayland-client` crate to bind `ext-session-lock-v1`.
    - Create a full-screen, input-capturing surface.
- [ ] **3.3** Implement gRPC client (Tonic) to communicate with Sentinel.
- [ ] **3.4** UI sends heartbeat every 5 seconds.
- [ ] **3.5** Display exam content (WebView or embedded browser).

### Phase 4: Integrity & Trust (P3) — *Target: Week 8+*

**Goal:** Cryptographically prove the system is untampered.

- [ ] **4.1** Implement TPM Attestation using `tss-esapi` crate.
- [ ] **4.2** On startup, UI requests a "Quote" from TPM.
- [ ] **4.3** Send Quote to exam server for verification.
- [ ] **4.4** Add VM detection logic (CPUID, DMI, RDTSC).

---

## 4. Error Handling Strategy

| Scenario                     | Handling                                                                 |
| :--------------------------- | :----------------------------------------------------------------------- |
| eBPF load failure            | Log error, refuse to start exam. Show user-friendly message.             |
| Cgroup freeze failure        | Retry 3 times, then abort exam start. Log to server.                     |
| Heartbeat timeout            | Sentinel gracefully thaws all processes and exits. Exam marked "Interrupted". |
| Network filter load failure  | Fall back to `iptables` if available, or abort.                          |
| Wayland lock denied          | Refuse to start. Instruct user to use a supported compositor.            |
| TPM unavailable              | Warn user, allow exam if server permits "soft attestation".              |

---

## 5. Scalability Considerations

- **Multi-Interface XDP:** Attach to all network interfaces, not just `eth0`.
- **Dynamic DNS Refresh:** Re-resolve exam server IPs every 60 seconds.
- **Configurable Freeze Targets:** Allow `ring0.toml` config file to specify custom slices/services to freeze or allowlist.
- **Headless Mode:** Allow Sentinel to run without UI for automated testing or server-side deployments.

---

## 6. Testing Strategy

| Test Type       | Tool / Approach                                                      |
| :-------------- | :------------------------------------------------------------------- |
| Unit Tests      | `#[cfg(test)]` modules in each crate. Mock eBPF loaders.             |
| Integration     | Run in a VM with a test kernel. Use `libbpf-cargo` test harness.     |
| E2E             | Spin up a QEMU VM, run full exam scenario, verify network blocking.  |
| Fuzzing         | `cargo-fuzz` on IPC message parsing.                                 |

---

**This document is the single source of truth. All PRs must update MASTERY.md if they change architecture or roadmap.**
