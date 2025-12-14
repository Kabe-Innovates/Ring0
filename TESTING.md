# Ring0 Testing Guide

This document outlines the testing procedures for the current implementation of Ring0.

## Current Features to Test

### Phase 1.1: eBPF Loading
- **Test:** Run `make run` and check for "eBPF loaded successfully!" in logs.
- **Expected:** No errors, Sentinel starts without crashing.

### Phase 1.2: Tracepoint Attachment
- **Test:** Run `make run`, then in another terminal run `ls` or any command.
- **Verify:** Check `/sys/kernel/tracing/trace_pipe` for "Ring0: Process Started" messages.
- **Expected:** Each command execution logs an event.

## Daily Testing Checklist

- [ ] Build succeeds with `make build`
- [ ] Sentinel starts with `make run`
- [ ] eBPF loads without errors
- [ ] Tracepoint logs process starts
- [ ] No crashes or warnings in logs

## Notes

- Requires root privileges (`sudo`) for eBPF operations.
- Ensure debugfs is mounted for trace logs.
- Test on a clean system to avoid interference.

Last tested: 14/12/2025