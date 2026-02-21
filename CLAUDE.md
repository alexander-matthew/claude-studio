# Claude Studio - Plugin Suite

## Project Overview
Rust-based VST3/CLAP plugin suite for FL Studio using the **nih-plug** framework.
Built in WSL2, cross-compiled to Windows.

## Architecture
- **Workspace root**: `Cargo.toml` with members `plugins/*` and `xtask`
- **xtask**: Uses `nih_plug_xtask` for `cargo xtask bundle` commands
- **Plugins**: Each plugin lives in `plugins/<name>/` with its own `Cargo.toml`

## Current Plugins
- **chord-forge**: Algorithmic chord progression MIDI generator
  - `theory.rs`: Music theory primitives (scales, chords, voicings, progressions)
  - `params.rs`: nih-plug parameter definitions
  - `engine.rs`: Chord scheduling engine (returns events, no direct context access)
  - `lib.rs`: Plugin trait implementation, VST3/CLAP exports

## Key Patterns
- Engine returns `Vec<NoteEvent<()>>` to avoid borrow conflicts with `ProcessContext`
- Transport state is snapshot into `TransportState` struct before passing to engine
- All nih-plug dependencies come from git (not crates.io): `https://github.com/robbert-vdh/nih-plug.git`
- Cross-compile with: `cargo xtask bundle chord-forge --release --target x86_64-pc-windows-gnu`

## Build Commands
```bash
cargo build                    # Dev build
cargo test                     # Run unit tests
cargo xtask bundle chord-forge --release                              # Linux bundle
cargo xtask bundle chord-forge --release --target x86_64-pc-windows-gnu  # Windows bundle
```

## FL Studio Usage
1. Copy `target/bundled/chord-forge.vst3` to FL Studio's VST search path
2. Add as generator, route MIDI output to a synth (e.g., Serum)
3. Press play — chords generate synced to transport
