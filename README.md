# Water

The Splash repository: fabric, tiles, layers, seeps, profiles, receipts, and the
Splash loop.

## Crates

- `Element/Water` (rlib + bin) - Water itself: `Fabric` (`Legal`, `Enumerate`,
  `Strand`), `Port`, `Wire`, `Weave`, `Atom`, `Role`, `Seep` (`Check`), `Tile`
  (`Transition`, `Clone`), `State`, `Layer` (`Chain`), `LayerKind`, `Event`,
  `Profile` (`Fold`), `Promoter` (`Rule`, `Load`, `Classify`), `Repository`
  (`Path`, `Read`, `Merge`, `Write`), `Gap`, `Receipt`, `Report`, `Seal`,
  `Splash` (`Diff`, `Promote`, `Run`), `VSCode` (`Parse`, `Report`), `Example`,
  `Binary`. Re-exports the generator/probe crates below under their historical
  `Water::*` names (`Water::Map`, `Water::Surface`, `Water::Emit`,
  `Water::Shock`, `Water::Environment`, `Water::Typecheck`). No Rest, no napi.
- `Element/Water/Core` (`WaterCore`, rlib) - the light generation core behind
  Mountain's build dependency: `Home` plus re-exports of `Map`, `Surface`,
  `Emit` and `Token` from the crates below (no `#[path]` re-includes).
- `Element/Water/Map` (`WaterMap`, rlib) - `Map`: the Mountain name map (manual
  file ↔ Tile ↔ surface, written to `<water-dir>/maps/Mountain.json`).
- `Element/Water/Surface` (`WaterSurface`, rlib) - `Surface`: the generated
  FeatureSurface map (ProviderType -> VS Code surface, written to
  `<water-dir>/Generated/Water/LanguageFeatures.{rs,json}`).
- `Element/Water/Emit` (`WaterEmit`, rlib) - `Emit`: writes Mountain's
  `Configuration/Generated/` tree (`<Surface>.rs`, `Module.rs`, `Matrix.rs`) and
  the `Generated/Water` / `Override/Water` overlays.
- `Element/Water/Shock` (`WaterShock`, rlib) - Shock (one file per concept:
  `Resolve`, `Parse`, `Connect`, `SendText`, `SendPong`, `ReadText`, `Request`,
  `Evaluate`, `Call`, `Attach`, `Drain`, `Multi`, `MultiDrain`, `Switch`).
- `Element/Water/Environment` (`WaterEnvironment`, rlib) - `Environment`:
  ephemeral, role-scoped pnpm environments.
- `Element/Water/Typecheck` (`WaterTypecheck`, rlib) - `Typecheck`: tsrs
  in-process type-checking.
- `Element/Water/Harness` (`WaterHarness`, rlib) - `Harness`: the end-to-end
  live VS Code server run (ephemeral production environment, Rest server build,
  `node --inspect`, Shock attach/switch/drain, child cleanup); returns the
  drained events JSON.
- `Element/Water/Node` (`WaterNode`, rlib) - `Build`: applies the Node patch
  with git2, runs `./configure` / `make` / `make install`, resets and cleans the
  checkout, returns `<Prefix>/bin/node`.
- `Element/Water/Schema` (`WaterSchema`, rlib) - placeholder for the VS Code
  TypeScript schema parser (`languageFeatures.ts` + `extHost.api.impl.ts`);
  `Schema::Fn` returns `Not_Implemented` until the parser lands.
- `Element/Water/Events` (rlib) - the probe's memory and parameters: `Row`,
  `Store`, `Push`, `Take`, `MaxEvents`, `Parameters` (`Struct`, `Fn` from env,
  `Derive` from a Fabric's surfaces), `Serialize`.
- `Element/Water/Addon` (cdylib, napi-rs `probe.node`) - one file per concept:
  `DlInfo`, `Path`, `Check`, `Property`, `Set`, `Call`, `Text`, `Int`,
  `NewObject`, `Array`, `Install`, `Record`, `Drain`, `Exports`, `Probe`
  (`Compile::Probe!("Probe.ts")`), plus `Probe.ts` and `build.rs`
  (`napi_build::setup()` + `probe.node` symlink, no `cp`).
- `Element/Water/Compile` (proc macro) - `Compile::Probe!`: compiles a `.ts`
  file with Rest as a library at compile time and expands to the JS text.

## How the probe works

- `Probe.ts` is thin: no file operations, no buffers, no JSON. The addon
  supplies parameters (`globalThis.__WaterParams`: `MaxDepth`, `MaxEvents`,
  `Flow`, `ProbePath`, `PID`, `Surface`, `Hook`, `Weave`) and owns the store
  (`globalThis.__WaterNative.record` / `.drain`). The probe wraps `vscode`
  (Proxy), Node builtins, `RPCProtocol._remoteCall` and `child_process`, tracks
  the stack with `AsyncLocalStorage`, records re-entry and forwards child events
  over `process.send`.
- Events live in Rust memory (`Events::Store`, ring-bounded by
  `WATER_MAX_EVENTS`); children forward to the parent; `drain` serializes with
  `serde_json`.
- Shock (outside) attaches to one or more inspector/CDP endpoints, loads the
  addon in the target (`require(probe.node)` / `createRequire`), resumes the
  debugger, and drains the memory events via `Runtime.evaluate` → `Water drain`.
- Parameters are derivable: `Events::Parameters::Derive(Port, ProbePath)` builds
  them from a Fabric's surface list; `Events::Parameters::Fn(ProbePath)` reads
  `WATER_MAX_DEPTH`, `WATER_MAX_EVENTS`, `WATER_FLOW`, `WATER_SURFACES`,
  `WATER_HOOKS`, `WATER_WEAVE`.

## Commands

```sh
cargo test -p Water

# demo
cargo run -p Water -- <dir>

# parse the vendored VS Code tree into fabric.json + dictionary.json + a tile
cargo run -p Water -- vscode <Editor repo> <dir>

# reverse probe: load probe.node into one or more points (comma-separated)
WATER_PROBE_PATH=<abs>/probe.node cargo run -p Water -- shock 127.0.0.1:9231,127.0.0.1:9232 <dir>

# drain the in-memory events from those points and run Splash
cargo run -p Water -- drain 127.0.0.1:9231,127.0.0.1:9232 <dir>

# inside a Node process: build the addon, then preload probe.node
cargo build -p Addon            # produces Target/debug/probe.node (symlink, no cp)
node -r <abs>/probe.node app.js # events in memory; require('probe.node').drain() returns JSON
```

## Rule

Every `.ts`/`.js` that is included, parsed, read, ingested or run from Rust must
be compiled by Rest and live beside the `.rs` file that uses it (e.g.
`Addon/Probe.ts`, `Script/Attach/Attach.ts`, `Script/Drain/Drain.ts`,
`Script/Call/Call.ts`) - even the smallest string or expression
parsed/evaluated. No JavaScript expression is built in Rust: parameters are
passed as data (CDP `Runtime.callFunctionOn` arguments) and the code is compiled
TS.

## Mountain bridge, environment, typecheck

```sh
# name map: Mountain manual files (provenance) -> VS Code surface (maps/Mountain.json)
Water map <MountainRoot> <water-dir>

# FeatureSurface: ProviderType variant -> VS Code surface, written to
# <water-dir>/Generated/Water/LanguageFeatures.{rs,json} (Mountain-owned)
Water surface <CommonRoot> <MountainRoot> <water-dir>

# generated tree: Configuration/Generated/<VSCode surface>.rs + Module.rs + Matrix.rs,
# then Override/Water/** overlaid on the same paths (Overrides win)
Water emit <MountainRoot> <water-dir>

# ephemeral pnpm environment for a role (wipes and re-provisions the out dir)
Water environment <Editor> <out-dir> development|production|extension

# tsrs type-checking as a library (no CLI process) over <dir>/tsconfig.json
Water typecheck <dir>

# live VS Code server harness: env + Rest server + inspector + probe + drain;
# writes <water-dir>/Harness/events.json and prints a summary JSON
Water harness <Editor> <water-dir> <port>

# apply the Node patch, build Node into <prefix>, reset the checkout, print node path
Water node-build <Repo> <Patch> <Prefix>

# apply the Node patch with git2 (optionally reset the checkout)
Water node <Repo> <Patch> [--reset]

# miniature demo (default dir: Element/Water/Target/WaterDemo)
Water demo [dir]
```

## Naming authority

VS Code is the only naming authority: `surface` =
`VSCodeAPI/<namespace>/<method>` or `ExtHostRPC/<Shape>/$method`, `tile` =
`Mountain/<surface>`, generated file = `Configuration/Generated/<surface>.rs`.
Mountain manual paths (`manual`) are provenance only and are never used as
schema names. Generated + FeatureSurface artifacts are owned by Mountain
(`Configuration/Generated/`, overlaid from `Override/Water/`); Water keeps only
its data map (`maps/Mountain.json`) and `Target/` outputs.
