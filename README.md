# Water

The Splash repository: fabric, tiles, layers, seeps, profiles, receipts, and the Splash loop.

## What is here

- `Configuration/Source/` - the crate: `Fabric` (`Legal`, `Enumerate`, `Strand`), `Port`, `Wire`, `Weave`, `Atom`, `Role`, `Seep` (`Check`), `Tile` (`Transition`, `Clone`), `State`, `Layer` (`Chain`), `LayerKind`, `Event`, `Profile` (`Fold`), `Promoter` (`Rule`, `Load`, `Classify`), `Repository` (`Path`, `Read`, `Merge`, `Write`), `Gap`, `Receipt`, `Report`, `Seal`, `Splash` (`Diff`, `Promote`, `Run`), `VSCode` (`Parse`, `Report`), `Addon`, `Shock`, `Example`, `Binary`.
- `Addon/Probe.ts` - the surveyor probe, a TypeScript file compiled by Rest at compile time into the `Bootstrap` constant via `Compile::Probe!` (proc macro in `Compile/`, Rest as a library dependency; no build script, no `.cjs`).
- `Configuration/Source/Addon.rs` - native Node-API addon (`napi_register_module_v1`, cdylib): runs `Bootstrap` in the host context, wraps `vscode`/builtins/`RPCProtocol`/`child_process`, tracks the call stack, records re-entry, propagates into children via `NODE_OPTIONS=--require <probe.node>`, appends `events.jsonl`.
- `Configuration/Source/Shock.rs` - the reverse probe: attaches to a running Node/V8 inspector over WebSocket, injects the same `Bootstrap` via `Runtime.evaluate`, resumes with `Runtime.runIfWaitingForDebugger`.
- `Compile/` - proc macro crate (`Compile::Probe!`).

## Commands

```sh
cargo test -p Water

# demo
cargo run -p Water -- <dir>

# parse the vendored VS Code tree into fabric.json + dictionary.json + a tile
cargo run -p Water -- --vscode <Editor repo> <dir>

# run Splash on probe events
cargo run -p Water -- --events <events.jsonl> <dir>

# reverse probe: attach to `node --inspect-brk=127.0.0.1:9231 app.js`
WATER_PROBE_PATH=<abs>/probe.node cargo run -p Water -- --shock 127.0.0.1:9231 <dir>

# inside probe: copy the cdylib as probe.node and preload it
cp Target/debug/libWater.dylib probe.node
WATER_DIR=<dir> node -r ./probe.node app.js
```

Node requires the `.node` extension for addons, so the cdylib (`libWater.dylib`) is used as `probe.node`.
