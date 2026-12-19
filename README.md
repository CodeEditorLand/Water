# **Water**

<table>
	<tr>
		<td>
			<a href="https://GitHub.Com/CodeEditorLand/Water" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/last-commit/CodeEditorLand/Water?label=Update&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/last-commit/CodeEditorLand/Water?label=Update&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/last-commit/CodeEditorLand/Water?label=Update&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Update" title="Update" />
				</picture>
			</a>
			<br />
			<a href="https://GitHub.Com/CodeEditorLand/Water" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/issues/CodeEditorLand/Water?label=Issue&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/issues/CodeEditorLand/Water?label=Issue&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/issues/CodeEditorLand/Water?label=Issue&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Issue" title="Issue" />
				</picture>
			</a>
		</td>
		<td>
			<a href="https://github.com/CodeEditorLand/Water" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/stars/CodeEditorLand/Water?style=flat&label=Star&logo=github&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/stars/CodeEditorLand/Water?style=flat&label=Star&logo=github&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/stars/CodeEditorLand/Water?style=flat&label=Star&logo=github&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Star" title="Star" />
				</picture>
			</a>
			<br />
			<a href="https://GitHub.Com/CodeEditorLand/Water" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/downloads/CodeEditorLand/Water/total?label=Download&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/downloads/CodeEditorLand/Water/total?label=Download&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/downloads/CodeEditorLand/Water/total?label=Download&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Download" title="Download" />
				</picture>
			</a>
		</td>
	</tr>
</table>

The Splash Repository and Probe for `Land` 💧

> **The `VS Code` workbench declares thousands of API surfaces across
> `vscode.d.ts`, `extHost.protocol.ts` and the provider registries, while
> `Mountain` ⛰️ implements a hand-written subset. Nothing keeps a single ledger
> of what is declared, what was generated, what was actually observed at
> runtime, and what is still missing - so parity is guessed, not proven.**

_"Every surface is named by `VS Code`, emitted by generation, observed in a live
run, and reconciled against the gap - until the flow digest stops moving."_

[![License: CC0-1.0](https://img.shields.io/badge/License-CC0_1.0-lightgrey.svg)](https://github.com/CodeEditorLand/Water/tree/Current/LICENSE)
[<img src="https://editor.land/Image/Rust.svg" width="14" alt="Rust" />](https://www.rust-lang.org/)
[![Crates.io](https://img.shields.io/crates/v/Water.svg)](https://crates.io/crates/Water)
[<img src="https://editor.land/Image/Rust.svg" width="14" alt="Rust" />](https://www.rust-lang.org/)
[![Rust Version](https://img.shields.io/badge/Rust-1.95.0+-orange.svg)](https://www.rust-lang.org/)
[![Edition](https://img.shields.io/badge/Edition-2024-blue.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)

**[Rust API Documentation](https://rust.documentation.water.editor.land/)** 📖

---

## Overview 📋

**Water** is the Splash repository and probe for the **Land** Code Editor. It
models the editor's communication fabric as a technology-agnostic graph, keeps
every unit of work as a durable file-backed row, and drives a two-way loop
between the `VS Code` declaration and the running editor:

- **Forward** - parse the `VS Code` schema, derive the FeatureSurface map, map
  Mountain's manual files onto `VS Code` surfaces, and emit Mountain's
  `Configuration/Generated/` tree.
- **Reverse** - attach a probe addon to a live `VS Code` server, record every
  surface call in Rust memory, drain the events, normalize them against the
  schema, and classify replay parity.
- **Reconcile** - compute the declared / emitted / observed / gap ledger and run
  the whole pipeline to a digest-stable fixpoint.

The core model is the `Fabric`: `Port` rows (a `Surface`, `Boundary`, `Host` or
`Capability`) joined by directed `Wire` rows and selected into a legal `Weave`.
A `Wafer` is the working row while developing; a `Tile` is the durable row
written to the repository (`Water.redb` plus `tiles/<Route>/<slug>.json`). A
`Seep` validates one crossing of a wire, a `Layer` wraps a tile in an onion
chain, and `Splash` is the process that diffs the gap, promotes tiles and runs
one full loop pass.

**Water is engineered to:**

1. **Model the Fabric** - Declare ports, wires, weaves, seeps and layers so
   transport legality and technology selection are checked by rules, not by
   convention (`Fabric`, `Seep`, `Layer`).
2. **Generate Mountain's Tree** - Turn the `VS Code` schema and the Mountain
   name map into `Configuration/Generated/` (`Surfaces.rs`, `Contract.rs`,
   `Module.rs`, `Matrix.rs`) and the `Override/Water` overlay (`Map`, `Surface`,
   `Emit`).
3. **Probe a Live Server** - Load a napi-rs addon into a running `VS Code`
   server, wrap `vscode`, Node builtins, `RPCProtocol` and `child_process`, and
   keep the events in Rust memory (`Addon`, `Events`, `Shock`).
4. **Reconcile the Ledger** - Compute `coverage.json`, `reverse.json` and
   `parity.json` from the schema, the map and the observed events (`Coverage`,
   `Reverse`, `Parity`, `Policy`).
5. **Close the Loop** - Run schema → surface → emit → coverage → reverse →
   parity (plus an optional live harness pass) until the digest repeats (`Flow`,
   `Selfcheck`).

---

## Key Features 💧

**Fabric Legality** - `Fabric::Legal` decides whether a transport may cross a
wire, `Fabric::Enumerate` validates a technology selection into a legal weave,
and `Fabric::Strand` enumerates every legal path between two ports. Unknown
technologies and illegal wires are refused, never guessed.

**Durable Repository** - Water is a repository: tiles, layers, events, profiles,
receipts and decisions live as files whose path is their identity. Canonical
JSON is sealed by SHA-256; `Repository::Merge` owns the CRDT rule (none → write,
same digest → no-op, different digest → `Digest_Conflict`).

**Layer Chain** - Six layer kinds (`Middleware`, `Guard`, `Override`, `Retire`,
`Rollback`, `Relay`) ordered by precedence tens (10, 20, 30). `Layer::Chain`
orders the chain and refuses precedence collisions; the chain runs as an onion
around the provider.

**Splash Loop** - `Splash::Diff` computes the gap (declared - observed - tested

- implemented), `Splash::Promote` moves a tile to `Active` with a receipt, and
  `Splash::Run` is one full pass: fold profiles, observe tiles, promote
  mechanical rows, validate layers, write the repository, report.

**Name Map and FeatureSurface** - `Map` fuzzy-matches Mountain's manual files
against the exact `dictionary.json` surfaces by token overlap; `Surface` derives
the language-feature table 1:1 from `ProviderType::Enum` and the parsed
`VS Code` schema. Artifact names come from the parsed schema interface, never
hand-typed.

**Generated Tree** - `Emit` writes Mountain's `Configuration/Generated/` tree
using `quote`/`proc-macro2` (never `format!` Rust source): the sorted `Row`
table, the generic `Contract` runtime, thin `<Surface>.rs` modules, `Module.rs`
and `Matrix.rs`. Every emitted surface is gated against `dictionary.json` before
anything is written.

**Probe Addon** - `Addon` is a napi-rs `cdylib` (`probe.node`) that compiles
`Probe.ts` with `Compile::Probe!` at build time, supplies parameters and owns
the event store (`globalThis.__WaterNative.record` / `.drain`). Events live in
Rust memory (`Events::Store`, ring-bounded by `WATER_MAX_EVENTS`) and can be
persisted to a durable journal (`Events::Durable::Store`, bbtree tables over an
append-only journal) with a live socket line protocol.

**Shock Reverse Probe** - `Shock` is Splash reversed: an external client
resolves `webSocketDebuggerUrl` from `/json/list`, connects the inspector
WebSocket, loads the addon in the target (`createRequire`), and drains events
through `Runtime.evaluate`. One file per concept (`Resolve`, `Parse`, `Connect`,
`SendText`, `SendPong`, `ReadText`, `Request`, `Evaluate`, `Call`, `Attach`,
`Drain`, `Multi`, `MultiDrain`, `Switch`, `Failure`).

**Coverage Ledger** - `Coverage` writes `coverage.json` with sorted,
deduplicated `declared` / `emitted` / `observed` / `gap` sets plus
over-reporting lists (`emitted - declared`, `observed - declared`). Every set is
a `BTreeSet`, so the output is deterministic.

**Reverse Normalization** - `Reverse` normalizes every observed port 1:1 against
schema declared names first and dictionary-only surfaces second, writes
`reverse.json` and Mountain-side stub artifacts, and classifies each surface as
`observed`, `emitted`, `declared_only` or `unmatched`.

**Parity Classification** - `Parity` replays the recorded harness events against
the declared surface set, writes `parity.json` and a deterministic receipt under
`receipts/Parity.json`, and separates aliases and interface fields from the
callable declared set.

**Policy Classification** - `Policy` performs deterministic AST call-fact
classification of `VS Code` API surfaces into `policy.json` with effect and
strategy policy, observed stack evidence from `Harness/events.json`, and a
closure digest.

**Fixpoint Flow and Gates** - `Flow` runs the pipeline pass by pass until the
digest repeats or the pass cap is reached (`flow.json`); `Selfcheck` runs the
gates, proves `reverse` and `parity` are byte-deterministic across two runs,
checks `policy.json` and `receipts/`, and writes `selfcheck.json`.

**Live Harness** - `Harness` composes the whole live run in one function under a
child guard: argument validation, ephemeral `production` environment, Rest
server build or reuse, synthetic extension materialisation, node launch under
the inspector, attach/switch-on for both targets, drain, and cleanup.

**Procedural Extension** - `Extension` builds a runnable `water-probe` extension
from `Extension.ts` (Rest-compiled), `dictionary.json` and `policy.json`:
strategy maps (`FuzzSkip`, `Fuzzable`, `Mock`, `Sandbox`), generated argument
samples from `API.json`, and schema-derived `languages.register*Provider` call
sites for the synthetic path.

**Ephemeral Environments** - `Environment` provisions a throwaway, role-scoped
**pnpm** environment (`development`, `production`, `extension`) from the
Editor's `package.json`; the out directory is wiped and recreated on every call
and the Editor tree is never modified.

**In-Process Typecheck** - `Typecheck` calls `tsrs` as a library with a custom
diagnostic sink and writes structured `diagnostics.json`; no CLI process is
spawned.

**Patched Node** - `Node` applies the unified patch with `git2` (never
`git apply` or a shell command), builds with `./configure` / `make` /
`make install`, resets and cleans the checkout even on failure, and returns
`<Prefix>/bin/node`.

**Compile-Time TypeScript** - `Compile::Probe!` compiles a `.ts` file with
**Rest as a library** at compile time and expands to the emitted JavaScript
string literal - no build script, no separate step, no Rest binary.

---

## Core Architecture Principles 🏗️

| Principle                      | Description                                                                                                                                                                                                   | Key Components                             |
| ------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------ |
| **VS Code Names Everything**   | `VS Code` is the only naming authority. `surface` = `VSCodeAPI/<namespace>/<method>` or `ExtHostRPC/<Shape>/$method`, `tile` = `Mountain/<surface>`, generated file = `Configuration/Generated/<surface>.rs`. | `Token`, `Map`, `Surface`, `Emit`          |
| **All JavaScript Is Compiled** | Every `.ts`/`.js` included, parsed, read, ingested or run from Rust is compiled by **Rest** and lives beside the `.rs` file that uses it. No JavaScript expression is built in Rust.                          | `Compile`, `Addon`, `Script`, `Extension`  |
| **Parameters Are Data**        | Parameters cross the boundary as data (`globalThis.__WaterParams`, CDP `Runtime.callFunctionOn` arguments); the code is compiled TypeScript.                                                                  | `Events::Parameters`, `Shock`, `Addon`     |
| **Deterministic Repository**   | Path is identity; canonical JSON sealed by SHA-256; idempotent upserts; sorted `BTreeSet` outputs; `Digest_Conflict` on two different digests for one key.                                                    | `Repository`, `Seal`, `Coverage`, `Parity` |
| **Two-Way Reconciliation**     | Forward generation and reverse observation meet in one ledger. The loop runs until the digest stops moving.                                                                                                   | `Flow`, `Coverage`, `Reverse`, `Parity`    |
| **Explicit Refusal**           | Every module documents what it refuses and returns a named error instead of guessing or silently dropping a row.                                                                                              | All crates                                 |

---

## System Architecture 🏗️

```mermaid
graph LR
    classDef forward  fill:#d4f5d4,stroke:#27ae60,stroke-width:1px,color:#0a3a0a;
    classDef reverse  fill:#e0f0ff,stroke:#2471a3,stroke-width:1px,color:#001030;
    classDef ledger   fill:#fff3c0,stroke:#f39c12,stroke-width:1px,color:#5a3e00;
    classDef live     fill:#f0d0ff,stroke:#9b59b6,stroke-width:1px,color:#2c0050;
    classDef external fill:#ebebeb,stroke:#888,stroke-width:1px,stroke-dasharray:5 5,color:#333;

    subgraph FORWARD["Forward - Declaration to Generated Tree"]
        Schema["Schema - languageFeatures.ts + extHost.api.impl.ts"]:::forward
        Surface["Surface - ProviderType → VSCodeAPI/languages/*"]:::forward
        Map["Map - Mountain manual file ↔ Tile ↔ surface"]:::forward
        Emit["Emit - Configuration/Generated + Override/Water"]:::forward
        Policy["Policy - AST call-fact classification"]:::forward
        Schema --> Surface
        Schema --> Policy
        Map --> Emit
        Surface --> Emit
    end

    subgraph LIVE["Live - Harness and Probe"]
        Env["Environment - ephemeral pnpm role env"]:::live
        Rest["Rest - server build (library)"]:::live
        Node["node --inspect + synthetic extension"]:::live
        Addon["Addon - probe.node (napi-rs)"]:::live
        Events["Events - ring store + durable journal"]:::live
        Env --> Rest --> Node --> Addon --> Events
    end

    subgraph REVERSE["Reverse - Inspector and Drain"]
        Shock["Shock - CDP attach / call / drain"]:::reverse
        Splash["Splash - Diff / Promote / Run"]:::reverse
        Shock --> Addon
        Shock --> Events
        Events --> Splash
    end

    subgraph LEDGER["Reconcile - One Deterministic Ledger"]
        Coverage["Coverage - coverage.json"]:::ledger
        Reverse["Reverse - reverse.json + stubs"]:::ledger
        Parity["Parity - parity.json + receipts"]:::ledger
        Flow["Flow - fixpoint flow.json"]:::ledger
        Selfcheck["Selfcheck - gates selfcheck.json"]:::ledger
        Coverage --> Flow
        Reverse --> Flow
        Parity --> Flow
        Flow --> Selfcheck
    end

    Editor["Editor checkout - Dependency/Microsoft/Dependency/Editor"]:::external
    Mountain["Mountain ⛰️ - Generated/Override tree"]:::external

    Editor --> Schema
    Editor --> Env
    Editor --> Policy
    Emit --> Mountain
    Surface --> Coverage
    Map --> Coverage
    Events --> Coverage
    Events --> Reverse
    Events --> Parity
    Schema --> Reverse
    Schema --> Parity
    Policy --> Reverse
```

**Connection paths:**

| Path                           | Protocol / Mechanism                 | Use Case                                                     |
| ------------------------------ | ------------------------------------ | ------------------------------------------------------------ |
| Editor 📄 → Water 💧 (forward) | Source parse + Rest library          | Schema, surface map, policy and generated tree               |
| Water 💧 → Mountain ⛰️         | `Configuration/Generated/` + Overlay | Generated row table, contract runtime and authored overrides |
| Harness 💧 → Rest 🌊           | In-process library call              | Server build or reuse for the live run                       |
| Harness 💧 → Node 💻           | `node --inspect` + inspector         | Launch the server and extension host under the inspector     |
| Shock 💧 → Addon 🔌            | CDP `Runtime.evaluate`               | Load `probe.node`, switch, call and drain events             |
| Addon 🔌 → Events 💧           | In-process Rust memory + journal     | Ring-bounded event store and durable ledger                  |
| Events 💧 → Splash 💧          | Drained JSON                         | Reverse normalization, parity and coverage                   |
| Flow 💧 → Selfcheck 💧         | Library calls                        | Fixpoint digest and determinism gates                        |

---

## Key Components 🧩

| Component       | Path                                          | Description                                                                                                                                                                                                                         |
| --------------- | --------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Library Entry   | `Configuration/Source/Library.rs`             | Declares the Water modules and re-exports the generator/probe crates under `Water::*` names.                                                                                                                                        |
| CLI             | `Configuration/Source/Binary.rs`              | `Water` clap binary: `demo`, `vscode`, `map`, `surface`, `emit`, `schema`, `coverage`, `reverse`, `parity`, `policy`, `flow`, `selfcheck`, `environment`, `typecheck`, `shock`, `switch`, `drain`, `harness`, `node`, `node-build`. |
| Fabric Model    | `Configuration/Source/Fabric.rs`              | Ports, wires and weaves; `Legal`, `Enumerate`, `Strand`.                                                                                                                                                                            |
| Wafer / Tile    | `Configuration/Source/Wafer.rs`, `Tile.rs`    | Development working row and durable repository row; state machine transitions.                                                                                                                                                      |
| Splash          | `Configuration/Source/Splash.rs`              | `Diff`, `Promote` and one full `Run` pass.                                                                                                                                                                                          |
| Repository      | `Configuration/Source/Repository.rs`          | Path mapping, canonical JSON write/read and the CRDT `Merge` rule.                                                                                                                                                                  |
| Seep / Layer    | `Configuration/Source/Seep.rs`, `Layer.rs`    | Hop validation and the layer chain (precedence tens, collision refusal).                                                                                                                                                            |
| Profile / Event | `Configuration/Source/Profile.rs`, `Event.rs` | In/out calls, bytes, latency percentiles, error count and digest.                                                                                                                                                                   |
| VSCode Adapter  | `Configuration/Source/VSCode.rs`              | Parses `vscode.d.ts`, `extHost.protocol.ts`, extension manifests and contrib areas into a `Fabric`.                                                                                                                                 |
| Token           | `Configuration/Source/Token.rs`               | PascalCase splitting, plural-tolerant token equality, whole-name keys (logic lives in `Lexical`).                                                                                                                                   |
| Core            | `Core/` (`WaterCore`)                         | Light generation core behind Mountain's build dependency: `Home` plus `Map`, `Surface`, `Emit`, `Token`.                                                                                                                            |
| Map             | `Map/` (`WaterMap`)                           | Mountain name map (`maps/Mountain.json`).                                                                                                                                                                                           |
| Surface         | `Surface/` (`WaterSurface`)                   | FeatureSurface map (`Generated/Water/<Interface>.{rs,json}`).                                                                                                                                                                       |
| Emit            | `Emit/` (`WaterEmit`)                         | Mountain's `Configuration/Generated/` tree and `Override/Water` overlay.                                                                                                                                                            |
| Shock           | `Shock/` (`WaterShock`)                       | Probe from the outside: inspector resolve, connect, attach, call, drain, switch.                                                                                                                                                    |
| Environment     | `Environment/` (`WaterEnvironment`)           | Ephemeral, role-scoped pnpm environments.                                                                                                                                                                                           |
| Typecheck       | `Typecheck/` (`WaterTypecheck`)               | In-process `tsrs` type-checking with structured diagnostics.                                                                                                                                                                        |
| Harness         | `Harness/` (`WaterHarness`)                   | Live `VS Code` server orchestration and child cleanup.                                                                                                                                                                              |
| Node            | `Node/` (`WaterNode`)                         | Node patch apply (`git2`), build and provision.                                                                                                                                                                                     |
| Schema          | `Schema/` (`WaterSchema`)                     | `VS Code` TypeScript schema parser (`languageFeatures.ts` + `extHost.api.impl.ts`).                                                                                                                                                 |
| Coverage        | `Coverage/` (`WaterCoverage`)                 | Declared/emitted/observed/gap ledger (`coverage.json`).                                                                                                                                                                             |
| Reverse         | `Reverse/` (`WaterReverse`)                   | Observed-to-schema normalization, `reverse.json`, Mountain stubs.                                                                                                                                                                   |
| Parity          | `Parity/` (`WaterParity`)                     | Replay parity classification (`parity.json`) and receipts.                                                                                                                                                                          |
| Policy          | `Policy/` (`WaterPolicy`)                     | Deterministic AST call-fact classification (`policy.json`).                                                                                                                                                                         |
| Flow            | `Flow/` (`WaterFlow`)                         | Two-way fixpoint (`flow.json`) and selfcheck gates (`selfcheck.json`).                                                                                                                                                              |
| Events          | `Events/` (`Events`)                          | Probe memory: `Row`, ring `Store`, durable ledger, live socket protocol, `Parameters`, `Serialize`.                                                                                                                                 |
| Addon           | `Addon/` (`probe.node`)                       | napi-rs shell over `Events`: install, record, drain, open, flush, `Compile::Probe!("Probe.ts")`.                                                                                                                                    |
| Compile         | `Compile/` (proc macro)                       | `Compile::Probe!`: compile `.ts` with Rest as a library at build time.                                                                                                                                                              |
| Script          | `Script/` (`Script`)                          | Injected scripts as separate `.ts` files compiled by Rest (`Attach`, `Call`, `Drain`, `Switch`).                                                                                                                                    |
| Extension       | `Extension/` (`Extension`)                    | Procedural reverse-probe extension and synthetic provider call sites.                                                                                                                                                               |
| Example         | `Example/`                                    | Miniature demo fabrics and record/passthrough examples.                                                                                                                                                                             |

---

## Crates 🧩

| Crate                                 | Path                        | Role                                                                                                 |
| ------------------------------------- | --------------------------- | ---------------------------------------------------------------------------------------------------- |
| `Water`                               | `Element/Water`             | Water itself (rlib + bin): model, unit, repository, Splash loop, CLI and `Water::*` re-exports.      |
| `WaterCore`                           | `Element/Water/Core`        | Light generation core behind Mountain's build dependency.                                            |
| `WaterMap`                            | `Element/Water/Map`         | Mountain name map (`maps/Mountain.json`).                                                            |
| `WaterSurface`                        | `Element/Water/Surface`     | FeatureSurface map (`Generated/Water/<Interface>.{rs,json}`).                                        |
| `WaterEmit`                           | `Element/Water/Emit`        | Mountain `Configuration/Generated/` tree and `Override/Water` overlay.                               |
| `WaterShock`                          | `Element/Water/Shock`       | The probe from the outside (inspector attach, call, drain, switch).                                  |
| `WaterEnvironment`                    | `Element/Water/Environment` | Ephemeral, role-scoped pnpm environments.                                                            |
| `WaterTypecheck`                      | `Element/Water/Typecheck`   | `tsrs` in-process type-checking.                                                                     |
| `WaterHarness`                        | `Element/Water/Harness`     | End-to-end live `VS Code` server run; returns the drained events JSON.                               |
| `WaterNode`                           | `Element/Water/Node`        | Apply the Node patch with `git2`, build, reset and provision `<Prefix>/bin/node`.                    |
| `WaterSchema`                         | `Element/Water/Schema`      | `VS Code` TypeScript schema parser (`languageFeatures.ts` + `extHost.api.impl.ts`).                  |
| `WaterCoverage`                       | `Element/Water/Coverage`    | Declared/emitted/observed/gap coverage ledger (`coverage.json`).                                     |
| `WaterReverse`                        | `Element/Water/Reverse`     | Observed-to-schema normalization, `reverse.json` and Mountain-side stubs.                            |
| `WaterParity`                         | `Element/Water/Parity`      | Replay parity classification (`parity.json`) and receipts.                                           |
| `WaterPolicy`                         | `Element/Water/Policy`      | Deterministic AST call-fact classification of `VS Code` API surfaces (`policy.json`).                |
| `WaterFlow`                           | `Element/Water/Flow`        | Two-way fixpoint (`flow.json`) and selfcheck gates (`selfcheck.json`).                               |
| `Events`                              | `Element/Water/Events`      | Probe memory and parameters: `Row`, `Store`, `Push`, `Take`, `MaxEvents`, `Parameters`, `Serialize`. |
| `Addon`                               | `Element/Water/Addon`       | napi-rs `cdylib` (`probe.node`): one file per concept plus `Probe.ts` and `build.rs`.                |
| `Compile`                             | `Element/Water/Compile`     | Proc macro `Compile::Probe!`: compile a `.ts` file with Rest as a library.                           |
| `Script`                              | `Element/Water/Script`      | Injected scripts (`Attach`, `Call`, `Drain`, `Switch`) as `.ts` files compiled by Rest.              |
| `Extension`                           | `Element/Water/Extension`   | Procedural reverse-probe extension, policy strategy maps and synthetic providers.                    |
| `ExampleRecord`, `ExamplePassthrough` | `Element/Water/Example/*`   | Example crates for the recorded and passthrough paths.                                               |

No `Rest` dependency in the model crates and no napi in the core: the addon is
the only native edge.

---

## How the Probe Works 🔌

- `Probe.ts` is thin: no file operations, no buffers, no JSON. The addon
  supplies parameters (`globalThis.__WaterParams`: `MaxDepth`, `MaxEvents`,
  `Flow`, `ProbePath`, `PID`, `Surface`, `Hook`, `Weave`) and owns the store
  (`globalThis.__WaterNative.record` / `.drain`). The probe wraps `vscode`
  (Proxy), Node builtins, `RPCProtocol._remoteCall` and `child_process`, tracks
  the stack with `AsyncLocalStorage`, records re-entry and forwards child events
  over `process.send`.
- Events live in Rust memory (`Events::Store`, ring-bounded by
  `WATER_MAX_EVENTS`); children forward to the parent; `drain` serializes with
  `serde_json`. `Events::Durable::Store` adds an append-only journal with bbtree
  tables over it, exposed through the `Open` / `Flush` napi exports and the live
  socket line protocol.
- Shock (outside) attaches to one or more inspector/CDP endpoints, loads the
  addon in the target (`require(probe.node)` / `createRequire`), resumes the
  debugger, and drains the memory events via `Runtime.evaluate` → `Water drain`.
- Parameters are derivable: `Events::Parameters::Derive(Port, ProbePath)` builds
  them from a Fabric's surface list; `Events::Parameters::Fn(ProbePath)` reads
  `WATER_MAX_DEPTH`, `WATER_MAX_EVENTS`, `WATER_FLOW`, `WATER_SURFACES`,
  `WATER_HOOKS`, `WATER_WEAVE`.

---

## Project Structure 🗺️

```text
Water/
├── Configuration/
│   └── Source/                 # Water crate root, model, unit, repository, CLI
│       ├── Library.rs          # Module index and Water::* re-exports
│       ├── Binary.rs           # Water CLI (clap)
│       ├── Fabric.rs           # Port, Wire, Weave, Legal/Enumerate/Strand
│       ├── Wafer.rs            # Development working row and transitions
│       ├── Tile.rs             # Durable repository row
│       ├── State.rs            # Tile states
│       ├── Layer.rs            # Layer chain and precedence
│       ├── LayerKind.rs        # Middleware, Guard, Override, Retire, Rollback, Relay
│       ├── Seep.rs             # One crossing of a wire
│       ├── Splash.rs           # Diff, Promote, Run
│       ├── Repository.rs       # Path, Read, Merge, Write
│       ├── Profile.rs          # Calls, bytes, latency percentiles, errors
│       ├── Promoter.rs         # Rule, Load, Classify
│       ├── Receipt.rs / Report.rs / Seal.rs / Gap.rs / Event.rs
│       ├── VSCode.rs           # VS Code repository adapter
│       └── Token.rs            # Token helpers (logic in Lexical)
├── Core/                       # WaterCore - generation core for Mountain build
├── Map/                        # WaterMap - Mountain name map
├── Surface/                    # WaterSurface - FeatureSurface map
├── Emit/                       # WaterEmit - Generated/Override tree
├── Schema/                     # WaterSchema - VS Code TypeScript schema parser
├── Policy/                     # WaterPolicy - AST call-fact classification
├── Coverage/                   # WaterCoverage - coverage ledger
├── Reverse/                    # WaterReverse - normalization and stubs
├── Parity/                     # WaterParity - replay parity and receipts
├── Flow/                       # WaterFlow - fixpoint flow and selfcheck gates
├── Shock/                      # WaterShock - inspector attach/call/drain
├── Harness/                    # WaterHarness - live server orchestration
├── Environment/                # WaterEnvironment - ephemeral pnpm envs
├── Typecheck/                  # WaterTypecheck - tsrs in-process typecheck
├── Node/                       # WaterNode - patch, build, provision Node
│   ├── Build.rs
│   └── Patch/Node.patch
├── Events/                     # Events - probe memory and parameters
├── Addon/                      # probe.node (napi-rs)
│   ├── Probe.ts
│   └── build.rs
├── Compile/                    # Compile::Probe! proc macro (Rest as a library)
├── Script/                     # Attach/Call/Drain/Switch .ts compiled by Rest
├── Extension/                  # Procedural reverse-probe extension
├── Example/                    # Record / Passthrough examples
├── Test/
│   └── Assembly.rs             # Element assembly tests
├── Cargo.toml
└── README.md
```

---

## In the Land Project 🔌

**Water** is the generation, probing and reconciliation layer of the **Land**
Code Editor. It reads the vendored `VS Code` tree, produces the generated rows
and overlays that **Mountain** ⛰️ compiles, probes a live server started by
**Rest** 🌊 and **SideCar** 🚃, and keeps the declared / emitted / observed
ledger deterministic so the loop can converge.

**Water** sits alongside **Rest** 🌊 (the bundler and server build pipeline),
**Common** 🧩 (the shared abstract foundation and `ProviderType` definitions),
**Cocoon** 🦋 (the extension host), **Sky** 🌌 (the workbench UI) and **Air** 🪁
(the background daemon).

### Integration 🔗

| Consumer        | How Water is Used                                                                                                                |
| --------------- | -------------------------------------------------------------------------------------------------------------------------------- |
| **Mountain** ⛰️ | Depends on `WaterCore` as a build-dependency; compiles the emitted `Configuration/Generated/` tree and `Override/Water` overlay. |
| **Rest** 🌊     | Compiled by `Compile::Probe!` as a library at build time; builds or reuses the server for the live harness.                      |
| **Common** 🧩   | Supplies `ProviderType::Enum` and the shared schema types the surface map is derived from.                                       |
| **Cocoon** 🦋   | The extension host under test; receives the synthetic `water-probe` extension during the live run.                               |
| **Sky** 🌌      | The workbench whose `vscode` API is wrapped by the probe and fuzzed by the extension.                                            |
| **SideCar** 🚃  | The Node binary the patched Node is provisioned into; `WaterNode` returns `<Prefix>/bin/node`.                                   |
| **Air** 🪁      | The background daemon that shares the workspace crate conventions and token helpers.                                             |

### Naming Authority 🧭

`VS Code` is the only naming authority:

- `surface` = `VSCodeAPI/<namespace>/<method>` or `ExtHostRPC/<Shape>/$method`
- `tile` = `Mountain/<surface>`
- generated file = `Configuration/Generated/<surface>.rs`

Mountain manual paths (`manual`) are provenance only and are never used as
schema names. Generated and FeatureSurface artifacts are owned by Mountain
(`Configuration/Generated/`, overlaid from `Override/Water/`); Water keeps only
its data map (`maps/Mountain.json`) and `Target/` outputs.

### The Rest Rule 📏

Every `.ts`/`.js` that is included, parsed, read, ingested or run from Rust must
be compiled by **Rest** and live beside the `.rs` file that uses it (e.g.
`Addon/Probe.ts`, `Script/Attach/Attach.ts`, `Script/Drain/Drain.ts`,
`Script/Call/Call.ts`) - even the smallest string or expression
parsed/evaluated. No JavaScript expression is built in Rust: parameters are
passed as data (CDP `Runtime.callFunctionOn` arguments) and the code is compiled
TypeScript.

---

## Getting Started 🚀

### Prerequisites 📦

- **Rust** 1.95.0 or later (edition 2024; the workspace pins a nightly toolchain
  with `rustfmt`, `clippy` and `rust-src`)
- **Node.js** and **pnpm** for `Environment`, `Harness` and the addon build
- A `VS Code` checkout at `Dependency/Microsoft/Dependency/Editor` for the
  schema, surface, policy and live paths
- A Node checkout for `WaterNode` patch/build (patch lives in
  `Node/Patch/Node.patch`)

### Build 📦

```bash
cd Element/Water
cargo build -p Water
cargo build -p Addon   # produces Target/debug/probe.node (symlink, no cp)
```

### Test 🧪

```bash
# Run the Water assembly tests
cargo test -p Water

# Run the crate suites
cargo test -p WaterCoverage
cargo test -p WaterFlow
cargo test -p WaterPolicy
cargo test -p WaterReverse
cargo test -p WaterParity
cargo test -p WaterEmit
cargo test -p WaterMap
cargo test -p WaterSurface
cargo test -p WaterSchema
cargo test -p WaterHarness
cargo test -p WaterNode
cargo test -p Events
cargo test -p Extension
cargo test -p Script

# Run with logging
RUST_LOG=debug cargo test
```

### CLI 📟

```sh
# demo
cargo run -p Water -- demo

# parse the vendored VS Code tree into fabric.json + dictionary.json + a tile
cargo run -p Water -- vscode <Editor repo> <dir>

# name map: Mountain manual files (provenance) -> VS Code surface (maps/Mountain.json)
cargo run -p Water -- map <MountainRoot> <water-dir>

# FeatureSurface: ProviderType variant -> VS Code surface
cargo run -p Water -- surface <CommonRoot> <MountainRoot> <water-dir>

# generated tree: Configuration/Generated/<VSCode surface>.rs + Module.rs + Matrix.rs,
# then Override/Water/** overlaid on the same paths (Overrides win)
cargo run -p Water -- emit <MountainRoot> <water-dir>

# write schema.json from the Editor's VS Code schema files
cargo run -p Water -- schema <Editor> <water-dir>

# compute the coverage ledger (declared/emitted/observed/gap)
cargo run -p Water -- coverage <Editor> <water-dir>

# reverse observed events into Mountain-side stubs (reverse.json)
cargo run -p Water -- reverse <water-dir>

# classify replay parity and write parity.json + receipts
cargo run -p Water -- parity <water-dir>

# classify VS Code API surfaces into policy.json
cargo run -p Water -- policy <Editor> <water-dir>

# run the fixpoint flow (schema->surface->emit->coverage->reverse->parity)
# until digest-stable; --live runs the live harness inside each pass
cargo run -p Water -- flow <Editor> <water-dir> --max-passes 8 [--live]

# run the selfcheck gates and write selfcheck.json
cargo run -p Water -- selfcheck <water-dir>

# ephemeral pnpm environment for a role (wipes and re-provisions the out dir)
cargo run -p Water -- environment <Editor> <out-dir> development|production|extension

# tsrs type-checking as a library (no CLI process) over <dir>/tsconfig.json
cargo run -p Water -- typecheck <dir>

# reverse probe: load probe.node into one or more points (comma-separated)
WATER_PROBE_PATH=<abs>/probe.node cargo run -p Water -- shock 127.0.0.1:9231,127.0.0.1:9232 <dir>

# switch the probe on/off
cargo run -p Water -- switch 127.0.0.1:9231,127.0.0.1:9232 on|off

# drain the in-memory events from those points and run Splash
cargo run -p Water -- drain 127.0.0.1:9231,127.0.0.1:9232 <dir>

# live VS Code server harness: env + Rest server + inspector + probe + drain;
# writes <water-dir>/Harness/events.json and prints a summary JSON
cargo run -p Water -- harness <Editor> <water-dir> <port>

# apply the Node patch with git2 (optionally reset the checkout)
cargo run -p Water -- node <Repo> <Patch> [--reset]

# apply the Node patch, build Node into <prefix>, reset the checkout, print node path
cargo run -p Water -- node-build <Repo> <Patch> <Prefix>
```

Inside a Node process, build the addon and preload `probe.node`:

```sh
cargo build -p Addon
node -r <abs>/probe.node app.js # events in memory; require('probe.node').drain() returns JSON
```

### As a Library 📦

```rust
use Water::{Example, Splash};

// Run the miniature demo fabric in a directory
let Report = Example::Fn(std::path::Path::new("Target/WaterDemo"))?;

println!("tiles={} gap={} digest={}", Report.Tile, Report.Gap, Report.Digest);
```

```rust
use Water::Splash;

// One full loop pass over a Fabric and drained events
let Report = Splash::Run::Fn(&Fabric, &Repository, &Events)?;

println!("promoted={} receipts={}", Report.Active, Report.Receipt);
```

### Key Dependencies 🧩

| Crate                                     | Purpose                                                        |
| ----------------------------------------- | -------------------------------------------------------------- |
| `clap`                                    | CLI parsing for the `Water` binary                             |
| `serde`, `serde_json`                     | Canonical JSON rows, parameters and reports                    |
| `sha2`                                    | Content digests and repository seals                           |
| `redb`                                    | Durable store for tiles and the event ledger                   |
| `git2`                                    | Node patch apply and checkout reset without shell `git`        |
| `tokio`                                   | Async runtime for Shock, Harness and the CLI                   |
| `quote`, `proc-macro2`                    | Emitting Rust source for the generated tree                    |
| `napi` / `napi-build`                     | The `probe.node` addon                                         |
| `Rest`                                    | Compile-time TypeScript compilation (`Compile::Probe!`)        |
| `tsrs`                                    | In-process type-checking                                       |
| `Hosted`, `Lexical`, `Spatial`, `Tabular` | Workspace substrates for JSON, token helpers, paths and tables |
| `Common`                                  | Shared workspace types (workspace-internal crate)              |

---

## Compatibility 🔌

Water is designed to be compatible with:

| Target          | Integration                                                                                           |
| --------------- | ----------------------------------------------------------------------------------------------------- |
| **Mountain** ⛰️ | Consumes `WaterCore` as a build-dependency and compiles the generated tree and `Override/Water` rows. |
| **Rest** 🌊     | Compiled as a library by `Compile::Probe!`; builds or reuses the server in the live harness.          |
| **Common** 🧩   | Provides `ProviderType::Enum` and shared schema types for the FeatureSurface map.                     |
| **Cocoon** 🦋   | Extension host under test; hosts the synthetic `water-probe` extension.                               |
| **Sky** 🌌      | Workbench whose `vscode` API is wrapped by the probe.                                                 |
| **SideCar** 🚃  | Receives the patched Node binary from `WaterNode`.                                                    |
| **Air** 🪁      | Shares workspace crate conventions and substrate dependencies.                                        |

---

## API Reference 📖

- **[Rust API Documentation](https://rust.documentation.water.editor.land/)** 📖
- [WaterEmit](https://github.com/CodeEditorLand/Water/tree/Current/Emit/README.md) -
  generated contract, row table and override overlay
- [WaterHarness](https://github.com/CodeEditorLand/Water/tree/Current/Harness/README.md) -
  live server pipeline and cleanup guarantee
- [WaterNode](https://github.com/CodeEditorLand/Water/tree/Current/Node/README.md) -
  the Node patch, build and provision story

---

## Related Documentation 📖

- [Land Documentation](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/README.md) -
  complete documentation index
- [CHANGELOG](https://github.com/CodeEditorLand/Water/tree/Current/CHANGELOG.md) -
  version history
- **Rest** 🌊 - bundler and server build pipeline -
  [GitHub](https://github.com/CodeEditorLand/Rest)
- **Common** 🧩 - shared abstract foundation -
  [GitHub](https://github.com/CodeEditorLand/Common)
- **Mountain** ⛰️ - main application process -
  [GitHub](https://github.com/CodeEditorLand/Mountain)
- **Cocoon** 🦋 - extension host -
  [GitHub](https://github.com/CodeEditorLand/Cocoon)
- **Sky** 🌌 - workbench UI layer -
  [GitHub](https://github.com/CodeEditorLand/Sky)
- **SideCar** 🚃 - prebuilt Node sidecar -
  [GitHub](https://github.com/CodeEditorLand/SideCar)

---

## License ⚖️

This project is released into the public domain under the **Creative Commons CC0
Universal** license. You are free to use, modify, distribute, and build upon
this work for any purpose, without any restrictions. For the full legal text,
see the
[`LICENSE`](https://github.com/CodeEditorLand/Water/tree/Current/LICENSE) file.

---

## Changelog 📜

Stay updated with our progress! See
[`CHANGELOG.md`](https://github.com/CodeEditorLand/Water/tree/Current/CHANGELOG.md)
for a history of changes.

---

## Funding & Acknowledgements 🙏🏻

**Land** 🏞️ is proud to be an open-source endeavor. Our journey is significantly
supported by the organizations and projects that believe in the future of
open-source software.

This project is funded through
[NGI0 Commons Fund](https://NLnet.NL/commonsfund), a fund established by
[NLnet](https://NLnet.NL) with financial support from the European Commission's
[Next Generation Internet](https://ngi.eu) program. Learn more at the
[NLnet project page](https://NLnet.NL/project/Land).

<table>
	<thead>
		<tr>
			<th align="left">
				<strong>
					Land
				</strong>
			</th>
			<th align="left">
				<strong>
					PlayForm
				</strong>
			</th>
			<th align="left">
				<strong>
					NLnet
				</strong>
			</th>
			<th align="left">
				<strong>
					NGI0 Commons Fund
				</strong>
			</th>
		</tr>
	</thead>
	<tbody>
		<tr>
			<td align="left" valign="middle">
				<a href="https://editor.land">
					<img width="60" src="https://raw.githubusercontent.com/CodeEditorLand/Asset/refs/heads/Current/Logo/Land.svg" alt="Land" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://PlayForm.Cloud">
					<img width="76" src="https://raw.githubusercontent.com/PlayForm/Asset/refs/heads/Current/Logo/PlayForm.svg" alt="PlayForm" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://NLnet.NL">
					<img width="240" src="https://NLnet.NL/logo/banner.svg" alt="NLnet" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://NLnet.NL/commonsfund">
					<img width="240" src="https://NLnet.NL/image/logos/NGI0CommonsFund_tag_black_mono.svg" alt="NGI0 Commons Fund" />
				</a>
			</td>
		</tr>
	</tbody>
</table>

---

**Project Maintainers**: Source Open
([Source/Open@editor.land](mailto:Source/Open@editor.land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Water) |
[Report an Issue](https://github.com/CodeEditorLand/Water/issues) |
[Security Policy](https://github.com/CodeEditorLand/Water/security/policy)
