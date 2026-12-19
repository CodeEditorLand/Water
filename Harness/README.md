# Water · Harness: live VS Code server orchestration

`WaterHarness` is the end-to-end live-run harness for the Water probe. One call
runs the whole chain and returns the drained events as JSON:

```rust
WaterHarness::Harness::Fn(Editor, WaterDir, Port).await -> Result<serde_json::Value, String>
```

- `Editor`: the VS Code checkout (`Dependency/Microsoft/Dependency/Editor`).
- `WaterDir`: the harness output root, normally `Element/Water/Target`.
- `Port`: the node inspector port (`127.0.0.1:<Port>`).

## Pipeline

1. **Validate** (`Harness::Validate`): non-zero port, editor checkout with
   `package.json` and `src/`, usable `WaterDir`.
2. **Environment** (`Harness::Environment`): provisions `production` via
   `WaterEnvironment::Environment::Fn` into
   `<WaterDir>/Harness/Environment/production`.
3. **Server build** (`Harness::Server`): calls `Rest::Server::Fn` as a library
   (no Rest CLI) from `Element/Rest` under a serialised working-directory guard,
   then resolves Rest's `Layout::Default` target tree and picks `serve.js` (or
   `out/server-main.js`).
4. **Synthetic** (`Harness::Synthetic`): when `<WaterDir>/schema.json` exists,
   builds `Extension::Build::Synthetic::Fn` into
   `<server-root>/extensions/water-probe` before launch; otherwise a no-op.
5. **Launch** (`Harness::Launch`): spawns
   `node --inspect=127.0.0.1:<Port> <entry> --inspect-extensions` in the server
   root as a background child. `WATER_NODE` overrides the node binary.
   `--inspect-extensions` is VS Code's server CLI flag (Node rejects it before
   the script), so it sits after the entry.
6. **Ready / resolve** (`Harness::Ready`): polls `127.0.0.1:<Port>` (checking
   the child for early exit), then resolves the target with
   `WaterShock::Shock::Resolve::Fn` to its `ws://` debugger URL.
7. **Attach / switch** (`Harness::Fn`): resolves the probe path (`WATER_PROBE_PATH`,
   `<WaterDir>/probe.node`, `<WaterDir>/debug/probe.node`), attaches via
   `WaterShock::Shock::Multi::Fn`, switches on via
   `WaterShock::Shock::Switch::Multi` (`"on"`), and refuses any per-target
   `Error:` outcome.
8. **Drain** (`Harness::Events`): `WaterShock::Shock::MultiDrain::Fn` pairs are
   assembled into JSON (`events` flattened, `drained` per target, plus
   `environment`, `synthetic`, `targets`, `port`, `editor`, `waterDir`,
   `serverRoot`).
9. **Cleanup** (`Harness::Child`): `Stop` kills and reaps the server child on
   success and on every error path; `Drop` is the safety net.

## Commands

```sh
# offline tests (no live VS Code required)
cargo test -p WaterHarness

# build the crate
cargo build -p WaterHarness
```

## Live run prerequisites (not exercised by the tests above)

```sh
# probe addon (produces Target/debug/probe.node)
cargo build -p Addon

# a built VS Code server tree is produced by the harness itself via Rest::Server::Fn;
# node must be on PATH (or point WATER_NODE at the custom Node built by
# Element/Water/Node/Build.rs)
node --version
```

The live run itself is unrun in this crate's test gate: it requires the VS Code
editor checkout, a built `probe.node`, and a working node inspector. Call
`Harness::Fn(Editor, WaterDir, Port)` from a binary or integration harness with
those in place.

## Error labels

`Port_Invalid`, `Editor_Missing`, `Editor_Package_Missing`,
`Editor_Source_Missing`, `WaterDir_Invalid`, `WaterDir_Unwritable`,
`Environment_Failed: ...`, `Rest_Directory_Missing`, `Product_Not_Server: ...`,
`Cwd_Unavailable`, `Server_Build_Failed: ...`, `Server_Tree_Missing`,
`Server_Entry_Missing`, `Dictionary_Missing`, `Synthetic_Build_Failed: ...`,
`Node_Missing: ...`, `Node_Spawn_Failed: ...`, `Server_Exited: ...`,
`Inspector_Timeout`, `Child_Status_Failed`, `Probe_Missing`,
`Attach_Failed: ...`, `Switch_Failed: ...`, `Child_Stop_Failed`.

## Rule

Every `.ts`/`.js` that is included, parsed, read, ingested or run from Rust must
be compiled by Rest and live beside the `.rs` file that uses it; this crate
builds no JavaScript in Rust and shells out only to `node` (the external runtime
the harness exists to drive).
