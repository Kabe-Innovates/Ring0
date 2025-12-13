# Makefile for Project Ring0

.PHONY: all build build-ebpf build-sentinel build-ui run clean

# Constants
CARGO := cargo
TARGET_ARCH := bpfel-unknown-none
EBPF_PACKAGE := ring0-ebpf
SENTINEL_PACKAGE := ring0-sentinel
UI_PACKAGE := ring0-ui

# Default target
all: build

# 1. Build the eBPF Kernel Bytecode
# Requires nightly rust and bpf-linker installed
build-ebpf:
	@echo "Building eBPF Bytecode..."
	$(CARGO) +nightly build --package $(EBPF_PACKAGE) \
		--release \
		--target=$(TARGET_ARCH) \
		-Z build-std=core

# 2. Build the Sentinel Daemon (Userspace)
build-sentinel: build-ebpf
	@echo "Building Sentinel Daemon..."
	$(CARGO) build --package $(SENTINEL_PACKAGE)

# 3. Build the UI (Placeholder for now)
build-ui:
	@echo "Building UI..."
	$(CARGO) build --package $(UI_PACKAGE)

# Build everything
build: build-sentinel build-ui

# Run the Sentinel (Requires Root)
run: build-sentinel
	@echo "Running Sentinel (sudo required)..."
	RUST_LOG=info sudo -E ./target/debug/$(SENTINEL_PACKAGE)

# Clean build artifacts
clean:
	$(CARGO) clean
