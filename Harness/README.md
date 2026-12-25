# [Water][Water] 💧 \ Harness: live VS Code server orchestration

`Harness` is the end-to-end live-run harness for the [Water][Water] 💧 probe.
One call runs the whole chain and returns the drained events as JSON:

```rust
Harness::Harness::Fn(Editor, WaterDir, Port).await -> Result<serde_json::Value, String>
```

- [`Editor`][Editor] 💻: the VS Code checkout
  (`Dependency/Microsoft/Dependency/Editor`).
- `WaterDir`: the harness output root, normally `Element/Water/Target`.
- `Port`: the node inspector port (`127.0.0.1:<Port>`).

## Pipeline

1. **Validate** (`Harness::Harness::Validate`): checks a non-zero port, an
   editor checkout with `package.json` and `src/`, and a usable `WaterDir`.
2. **Environment** (`Harness::Harness::Environment`): provisions `production`
   through `Environment::Environment::Fn` into
   `<WaterDir>/Harness/Environment/production`.
3. **Server build / reuse** (`Harness::Harness::Server`): the build is skipped
   when [Rest][Rest] ⛱️'s `Layout::Default` target already has `serve.js` (or
   `out/server-main.js`) and `extensions.manifest.json`. The harness prints
   `server reused` in that case. Set `WATER_REBUILD=1` to force
   `Rest::Server::Run::Fn::Fn`, which prints `server built`. A build runs as a
   library, not through the [Rest][Rest] ⛱️ CLI, from `Element/Rest` under a
   serialised working-directory guard.
4. **Synthetic** (`Harness::Harness::Synthetic`): when `<WaterDir>/Schema.json`
   exists, the harness builds `Extension::Build::Synthetic::Fn::Fn` into
   `<server-root>/extensions/water-probe` before launch. Otherwise the stage is
   a no-op. A schema without `<WaterDir>/Dictionary.json` refuses as
   `Dictionary_Missing`.
5. **Launch** (`Harness::Harness::Launch`): spawns
   `node --inspect=127.0.0.1:<Port> <entry>` in the server root. The VS Code
   server flags are `--host 127.0.0.1`,
   `--extensions-dir <server-root>/extensions`, `--port <ServerPort>`,
   `--without-connection-token`,
   `--user-data-dir <WaterDir>/Harness/Server/User` and
   `--server-data-dir <WaterDir>/Harness/Server/Data`. The extensions directory
   lets the server scan `extensions/water-probe` as a user extension.
   `WATER_NODE` overrides the node binary. `--extensionDevelopmentPath` and
   `--inspect-extensions` are **not** in the server's option table, so the
   harness does not pass them. On Unix the child is spawned with
   `process_group(0)` so the server and the extension host it forks form one
   process group.
6. **Extension host** (`Harness::Harness::ExtHost`): the VS Code server only
   forks an extension host when a client opens an `ExtensionHost` connection.
   This stage waits for the server port and performs the raw WebSocket upgrade
   with `skipWebSocketFrames=true`. It sends the `auth` / `sign` /
   `connectionType` control messages (`desiredConnectionType: 2`,
   `args: { language, port }`), reads the server's `{ debugPort }`, and keeps
   the socket alive for the run. The server's `ExtensionHostConnection.start`
   then forks the extension host with `--inspect=<debugPort>`. Before launch, a
   placeholder `node_modules/vsda` module without `validator`/`signer` exports
   is renamed to `vsda.disabled`. The server crashes every WebSocket upgrade
   when that directory exists as a stub. After the handshake the socket carries
   the extension host's `PersistentProtocol` stream.
   `Harness::Harness::ExtHost::Session` acknowledges frames, answers
   `MainThread*` RPC requests with harmless defaults, sends the
   `ExtensionHostInitData` JSON on `Ready`, sends `$initializeConfiguration` on
   `Initialized`, and exposes `Activate()` to send `$initializeWorkspace`.
7. **Ready / resolve** (`Harness::Harness::Ready`): polls `127.0.0.1:<Port>` and
   the extension-host inspector port, checking the child for early exit. It
   fetches `/json/list` from each and filters to targets whose type is absent or
   `node` and whose `webSocketDebuggerUrl` is non-empty. It returns the main
   target followed by the extension-host target. If the extension-host inspector
   does not appear before the deadline, the main target is still returned.
8. **Attach / switch** (`Harness::Harness::Fn`): resolves the probe path from
   explicit `WATER_PROBE_PATH`, `<WaterDir>/probe.node`,
   `<WaterDir>/debug/probe.node`, then `<Land>/Target/debug/probe.node`. It
   attaches through `Shock::Shock::Multi::Fn` to every resolved target and
   switches on through `Shock::Shock::Switch::Multi::Fn` (`"on"`). Any
   per-target `Error:` outcome is refused.
9. **Activate** (`Harness::Harness::Activate`): after attach/switch, sends
   `$initializeWorkspace` to `ExtHostWorkspace`. This makes
   `_startExtensionHost` run eager `*` activation, so `water-probe` activates
   against the armed probe. The init data carries the synthetic extension's
   `package.json` as its `ExtensionDescription` (`identifier` with `_lower`,
   file `extensionLocation`). It maps the extension id to its activation events
   (default `["*"]`) in `extensions.activationEvents`.
10. **Drain** (`Harness::Harness::Events`): polls `Shock::Shock::MultiDrain::Fn`
    every 500 ms and accumulates batches, because the probe store clears on
    drain. It stops once events arrive and then stay quiet for 2 s, with a 25 s
    cap. The drained batches are merged into the durable events ledger, and the
    full ledger is exported through
    `Harness::Harness::Output::Events::From_Store::Fn` as JSON so live-socket
    and earlier-run observations are retained. The result has `events`
    flattened, `drained` per session/target with `count`, per-target `counts`,
    and the run context (`environment`, `synthetic`, `targets`, `port`,
    `editor`, `waterDir`, `serverRoot`).
11. **Cleanup** (`Harness::Harness::Child` +
    `Harness::Harness::ExtHost::Session`): `Stop` kills the whole process group
    with `SIGTERM` then `SIGKILL` and reaps the server child on success and on
    every error path. This keeps the forked extension host (`bootstrap-fork`)
    from outliving the harness. `Session::drop` closes the extension-host
    connection. `Child::Guard::drop` is the safety net.

## Commands

```sh
# offline tests (no live VS Code required)
cargo test -p Harness

# build the crate
cargo build -p Harness
```

## Live run prerequisites (not exercised by the tests above)

```sh
# probe addon (produces Target/debug/probe.node at the Land root)
cargo build -p Addon

# a built VS Code server tree is produced by the harness itself via Rest::Server::Run::Fn::Fn
# on the first run, then reused (set WATER_REBUILD=1 to force a rebuild);
# node must be on PATH (or point WATER_NODE at the custom Node built by
# Element/Water/Node/Build.rs)
node --version
```

The live run itself is unrun in this crate's test gate: it requires the VS Code
editor checkout, a built `probe.node`, and a working node inspector. Call
`Harness::Harness::Fn(Editor, WaterDir, Port)` from a binary or integration
harness with those in place.

The extension-host connection starts the ext host process and exposes its
inspector target. `Harness::Harness::Activate` sends the minimal workbench
handshake on that connection (init data, configuration init, workspace init), so
the server activates the synthetic extension's `*` activation event. The harness
attaches the probe to both the main and extension host targets, so events
produced in either process are drained.

## Error labels

`Port_Invalid`, `Editor_Missing`, `Editor_Package_Missing`,
`Editor_Source_Missing`, `WaterDir_Invalid`, `WaterDir_Unwritable`,
`Environment_Failed: ...`, `Rest_Directory_Missing`, `Product_Not_Server: ...`,
`Cwd_Unavailable`, `Server_Build_Failed: ...`, `Server_Tree_Missing`,
`Server_Entry_Missing`, `Dictionary_Missing`, `Synthetic_Build_Failed: ...`,
`Node_Missing: ...`, `Node_Spawn_Failed: ...`, `Server_Exited: ...`,
`Inspector_Timeout`, `Child_Status_Failed`, `Probe_Missing`,
`Attach_Failed: ...`, `Switch_Failed: ...`, `Child_Stop_Failed`,
`Port_Unavailable`, `Server_Listen_Timeout`, `No_Inspector_URL`,
`connect:<message>`, `ExtHost_Prepare_Failed: ...`,
`ExtHost_Connect_Failed: ...`, `ExtHost_Handshake_Failed: ...`,
`ExtHost_Start_Failed: ...`, `ExtHost_Init_Timeout`, `ExtHost_Init_Failed`,
`ExtHost_Activate_Failed`, `Synthetic_Manifest_Missing`,
`Synthetic_Manifest_Invalid`, `Events_Store_Failed: ...`,
`Events_Store_Poisoned`, `Events_Live_Bind_Failed: ...`,
`Events_Export_Failed: ...`, `Logs_Capture_Failed: ...`,
`CDP_Digest_Failed: ...`, `CDP_Write_Failed: ...`.

## Rule

Every `.ts`/`.js` that is included, parsed, read, ingested or run from Rust must
be compiled by [Rest][Rest] ⛱️ and live beside the `.rs` file that uses it. This
crate builds no JavaScript in Rust and shells out only to `node`, the external
runtime the harness exists to drive.

---

## Reference Links 🔗

[Air]: https://GitHub.Com/CodeEditorLand/Air
[Cache]: https://GitHub.Com/CodeEditorLand/Cache
[Cocoon]: https://GitHub.Com/CodeEditorLand/Cocoon
[Common]: https://GitHub.Com/CodeEditorLand/Common
[Echo]: https://GitHub.Com/CodeEditorLand/Echo
[Editor]: https://GitHub.Com/DependencyCodeEditorLand/Editor
[Exchange]: https://GitHub.Com/CodeEditorLand/Exchange
[Grove]: https://GitHub.Com/CodeEditorLand/Grove
[Land]: https://GitHub.Com/CodeEditorLand/Land
[Maintain]: https://GitHub.Com/CodeEditorLand/Maintain
[Mist]: https://GitHub.Com/CodeEditorLand/Mist
[Mountain]: https://GitHub.Com/CodeEditorLand/Mountain
[Rest]: https://GitHub.Com/CodeEditorLand/Rest
[SideCar]: https://GitHub.Com/CodeEditorLand/SideCar
[Sky]: https://GitHub.Com/CodeEditorLand/Sky
[Vine]: https://GitHub.Com/CodeEditorLand/Vine
[Water]: https://GitHub.Com/CodeEditorLand/Water
[Wind]: https://GitHub.Com/CodeEditorLand/Wind
[Worker]: https://GitHub.Com/CodeEditorLand/Worker
