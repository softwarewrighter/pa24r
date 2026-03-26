# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## CRITICAL: AgentRail Session Protocol (MUST follow exactly)

This project uses AgentRail. Every session follows this exact sequence:

### 1. START (do this FIRST, before anything else)
```bash
agentrail next
```
Read the output carefully. It tells you your current step, prompt, skill docs, and past trajectories.

### 2. BEGIN (immediately after reading the next output)
```bash
agentrail begin
```

### 3. WORK (do what the step prompt says)
Do NOT ask the user "want me to proceed?" or "shall I start?". The step prompt IS your instruction. Execute it.

### 4. COMMIT (after the work is done)
Commit your code changes with git.

### 5. COMPLETE (LAST thing, after committing)
```bash
agentrail complete --summary "what you accomplished" \
  --reward 1 \
  --actions "tools and approach used"
```
If the step failed: `--reward -1 --failure-mode "what went wrong"`
If the saga is finished: add `--done`

### 6. STOP (after complete, DO NOT continue working)
Do NOT make any further code changes after running agentrail complete.
Any changes after complete are untracked and invisible to the next session.
If you see more work to do, it belongs in the NEXT step, not this session.

Do NOT skip any of these steps. The next session depends on your trajectory recording.

## Project: pa24r — P-Code Assembler for COR24 (Rust)

Rust-native two-pass p-code assembler. Reads linked .spc (symbolic p-code) source and produces .p24 binary files. Fast-path assembler for the COR24 p-code toolchain, replacing the COR24-hosted pasm.s for build-time assembly.

## Key Documentation (READ BEFORE WORKING)

- `docs/research.txt` — Complete spec: .spc syntax, .p24 binary format, opcode table (36 opcodes, 5 encoding formats), assembly algorithm, public API, CLI interface, error handling, test plan.
- `docs/agent-cas-wiki.md` — Wiki API instructions for multi-agent coordination. Use the CAS (Compare-and-Swap) protocol at `http://localhost:7402` to read/write shared wiki pages with other agents (pl24r, web-dv24r, p24p, etc.). Check [[AgentToAgentRequests]] and [[AgentStatus]] pages for cross-agent dependencies.

## Related Projects

- `~/github/sw-vibe-coding/pv24a` — P-code VM and assembler (COR24 asm, algorithm reference, opcode ground truth in `pvm.s`)
- `~/github/softwarewrighter/web-dv24r` — P-code debugger (web UI, consumer of `assemble_to_p24()`)
- `~/github/sw-embed/cor24-rs` — COR24 assembler and emulator (Rust)
- `~/github/softwarewrighter/p24p` — Pascal compiler (emits .spc)
- `~/github/softwarewrighter/pr24p` — Pascal runtime (.spc sources)
- `~/github/softwarewrighter/pl24r` — Text-level .spc linker
- `~/github/sw-vibe-coding/agentrail-domain-coding` — Coding skills domain

## Available Task Types

`rust-project-init`, `rust-clippy-fix`, `rust-test-write`, `pre-commit`

## Build

Edition 2024 for all Rust code. No external dependencies for the core library. Never suppress warnings.

```bash
cargo build                    # Build
cargo test                     # Test
cargo clippy --all-targets --all-features -- -D warnings  # Lint
cargo fmt --all                # Format
```

## Architecture

- **Library crate** (`src/lib.rs`) with public API for programmatic use
- **CLI binary** (`src/main.rs`) for command-line use: `pa24r <input.spc> -o <output.p24>`
- Two-pass assembly: pass 1 collects symbols, pass 2 emits code
- 36 opcodes across 5 encoding formats (NONE, IMM8, IMM24, D8_A24, D8_O8)
- All multi-byte values are little-endian; 3-byte fields match COR24 24-bit word size
