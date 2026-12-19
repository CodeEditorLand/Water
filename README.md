# Water

The Splash repository: fabric, tiles, layers, seeps, profiles, receipts, and the Splash loop.

## What is here

- `Configuration/Source/` - the Water crate (rlib): `Fabric` (`Legal`, `Enumerate`, `Strand`), `Port`, `Wire`, `Weave`, `Atom`, `Role`, `Seep` (`Check`), `Tile` (`Transition`, `Clone`), `State`, `Layer` (`Chain`), `LayerKind`, `Event`, `Profile` (`Fold`), `Promoter` (`Rule`, `Load`, `Classify`), `Repository` (`Path`, `Read`, `Merge`, `Write`), `Gap`, `Receipt`, `Report`, `Seal`, `Splash` (`Diff`, `Promote`, `Run`), `VSCode` (`Parse`, `Report`), `Probe`, `Shock`, `Example`, `Binary`.
- `Probe.rs` - `Bootstrap`: `Addon/Probe.ts` compiled by Rest at compile time through `Compile::Probe!` (Rest is a library dependency of the proc macro; no build script, no `.cjs`, no Rest binary).
- `Addon/` - the probe as a napi-rs addon crate (`Addon`): `Source/Library.rs` (`#[module_exports]` auto-install on load, runs `Water::Probe::Bootstrap` in the host context via `process.getBuiltinModule('vm').runInThisContext`, resolves its own path with `dladdr`), `build.rs` (`napi_build::setup()` plus a `probe.node` symlink in the profile dir), `Probe.ts` (the probe source).
- `Compile/` - proc macro crate (`Compile::Probe!`).
- `Shock.rs` - the reverse probe: attaches to one or more Node/V8 inspector or Chromium CDP endpoints (`/json/list` → WebSocket handshake → `Runtime.evaluate` with the same `Bootstrap` → `Runtime.runIfWaitingForDebugger`).

## Commands

```sh
cargo test -p Water

# demo
cargo run -p Water -- <dir>

# parse the vendored VS Code tree into fabric.json + dictionary.json + a tile
cargo run -p Water -- --vscode <Editor repo> <dir>

# run Splash on probe events
cargo run -p Water -- --events <events.jsonl> <dir>

# reverse probe at one or two points (comma-separated targets)
WATER_PROBE_PATH=<abs>/probe.node cargo run -p Water -- --shock 127.0.0.1:9231,127.0.0.1:9232 <dir>

# inside probe: build the addon, then preload probe.node
cargo build -p Addon            # produces Target/debug/probe.node (symlink, no cp)
WATER_DIR=<dir> node -r <abs>/probe.node app.js
```

`napi-rs` compiles the addon as `libAddon.dylib` (cdylib); Node requires the `.node`
extension to load an addon, so `Addon/build.rs` links `probe.node` to the cdylib in
the profile directory - `probe.node` is ready after `cargo build -p Addon` with no
copy step.
