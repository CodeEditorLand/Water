# [Water][Water] 💧 - Architecture

> [!NOTE] **Generation pipeline removed (2026-12-29).** The Water generation
> pipeline is retired: `Element/Water/Emit/`, `Element/Water/Target/`,
> `Element/Water/Research/Keys/` and `Element/Water/Compile/` are deleted (the
> `Compile` proc macro now lives in `Element/Maintain/Compile`), and
> `Element/Water` is excluded from the root Cargo workspace as a research
> archive. Maintain owns generation through `Maintain.Codegen.Protocol`,
> `Maintain.Codegen.Surface` and `Maintain.Codegen.LanguageFeatureSurface`; the
> generated trees are `Element/Mountain/Configuration/Generated/Surface/`,
> `Element/Mountain/Configuration/Override/Surface/`,
> `Element/Vine/Configuration/Generated/{RPC.rs,Module.rs,Protocol.proto}` and
> `Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts`. The sections
> below describe the historical pipeline and the remaining research crates. The
> preserved research-asset inventory and justification live in
> [Research.md](../../Research.md).

[**Water**][Water] 💧 was the Splash repository and probe of the
[**Land**][Land] 🏞️ Code Editor. Its surviving research crates model the
editor's communication fabric as a technology-agnostic graph and keep every unit
of work as a durable file-backed row; the retired pipeline drove a two-way loop
between the `VS Code` declaration and the running editor:

- **Forward** (retired 2026-12-29) parsed the `VS Code` schema, derived the
  `FeatureSurface` map, mapped schema surfaces to tiles and emitted
  [Mountain][Mountain] ⛰️'s generated tree. Maintain Codegen
  Surface/Protocol/LanguageFeatureSurface now own that generation; the Water
  `Surface` and `Emit` crates and their outputs are deleted.
- **Reverse** attaches a probe addon to a live `VS Code` server, records surface
  calls, drains events, normalizes them against the schema and classifies replay
  parity.
- **Reconcile** computed the declared / emitted / observed / gap ledger and ran
  the whole pipeline to a digest-stable fixpoint.

Paths in this document are relative to the [Water][Water] 💧 Element root unless
they name a sibling Element. `<Mountain>`, `<Vine>`, `<Cocoon>`, `<Wind>`,
`<Rest>` and `<Common>` are placeholders for those Element roots.

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Model](#model)
3. [Forward Pipeline (retired)](#forward-pipeline-retired)
4. [Reverse Pipeline](#reverse-pipeline)
5. [Reconcile Loop](#reconcile-loop)
6. [Generated Trees](#generated-trees)
7. [Ownership Boundaries](#ownership-boundaries)
8. [Gates](#gates)
9. [Related Documentation](#related-documentation)

---

## Overview 📋

| Attribute       | Value                                                                                                                                                                                                                                                      |
| --------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Language        | Rust (edition 2024), with TypeScript assets historically compiled by [Rest][Rest] ⛱️                                                                                                                                                                       |
| Crate targets   | `LibraryWater` (rlib) at `Configuration/Source/Library.rs`; [`Water`][Water] 💧 (bin) at `Configuration/Source/Binary.rs` (research archive, excluded from the workspace)                                                                                   |
| Model           | `Fabric → Weave → Strand → Seep → Tile → Layer → Water → Splash`                                                                                                                                                                                           |
| Repository      | Historical research output: `Target/Water.redb` plus `Target/Tile/<Route>/<slug>.json` projections, sealed by SHA-256; `Target/` is deleted                                                                                                                |
| Owned ledgers   | Historical research outputs: `Target/Coverage.json`, `Target/Policy.json`, `Target/Unobservable.json`, `Target/RouteState.json`, `Target/Replay.json`, `Target/Parity.json`; `Target/` is deleted                                                          |
| Generated trees | Historical Water Emit outputs; Maintain Codegen Surface/Protocol/LanguageFeatureSurface now own `<Mountain>/Configuration/Generated/Surface/`, `<Mountain>/Configuration/Override/Surface/`, `<Vine>/Configuration/Generated/` and `MainThreadProtocol.ts` |
| Shared identity | Historical research output `Target/SurfaceTable.{json,rs,ts}` written by `Core::Surface::Artifact::Table::Fn`                                                                                                                                              |
| Upstream        | [Rest][Rest] ⛱️'s compiled `VS Code` tree and schema parser; the vendored Editor checkout; [Rest][Rest]'s declared fact tables                                                                                                                             |
| Downstream      | [Mountain][Mountain] ⛰️ compiles the Maintain-owned generated tree behind `Surface_Generated` and override tree behind `Surface_Override`; [Vine][Vine] 🌿 and [Cocoon][Cocoon] 🦋 compile Maintain-owned generated trees                                    |

Historically, [Water][Water] 💧 was the generation, probing and reconciliation
layer of Land. It read the vendored `VS Code` tree, produced the generated rows
and overlays that [Mountain][Mountain] ⛰️ compiles, probed a live server started
by [Rest][Rest] ⛱️ and [SideCar][SideCar] 🚃, and kept the declared / emitted /
observed ledger deterministic so the loop could converge. Generation is retired
(2026-12-29); the surviving research crates retain the model, probing and
reconciliation contracts.

```mermaid
graph LR
    classDef forward  fill:#d4f5d4,stroke:#27ae60,stroke-width:1px,color:#0a3a0a;
    classDef reverse  fill:#e0f0ff,stroke:#2471a3,stroke-width:1px,color:#001030;
    classDef ledger   fill:#fff3c0,stroke:#f39c12,stroke-width:1px,color:#5a3e00;
    classDef live     fill:#f0d0ff,stroke:#9b59b6,stroke-width:1px,color:#2c0050;
    classDef external fill:#ebebeb,stroke:#888,stroke-width:1px,stroke-dasharray:5 5,color:#333;

    subgraph FORWARD["Forward (retired) - historical declaration to generated tree"]
        Schema["Schema - Rest schema parser"]:::forward
        Surface["Surface - FeatureSurface map (retired)"]:::forward
        Map["Map - exact surface to tile"]:::forward
        Emit["Emit - Generated and Override trees (retired)"]:::forward
        Policy["Policy - AST call-fact classification"]:::forward
        Schema --> Surface
        Schema --> Policy
        Surface --> Emit
        Map --> Emit
    end

    subgraph LIVE["Live - harness and probe"]
        Env["Environment - role-scoped pnpm env"]:::live
        Rest["Rest - server build or reuse"]:::live
        Node["node --inspect + synthetic extension"]:::live
        Addon["Addon - probe.node"]:::live
        Events["Events - ring store + durable journal"]:::live
        Env --> Rest --> Node --> Addon --> Events
    end

    subgraph REVERSE["Reverse - inspector and drain"]
        Shock["Shock - CDP attach, call, drain"]:::reverse
        Splash["Splash - Diff, Promote, Run"]:::reverse
        Shock --> Addon
        Shock --> Events
        Events --> Splash
    end

    subgraph LEDGER["Reconcile - one deterministic ledger"]
        Coverage["Coverage - Coverage.json"]:::ledger
        Reverse["Reverse - Reverse.json + stubs"]:::ledger
        Parity["Parity - Parity.json + receipts"]:::ledger
        Flow["Flow - fixpoint Flow.json"]:::ledger
        Selfcheck["Selfcheck - gates Selfcheck.json"]:::ledger
        Coverage --> Flow
        Reverse --> Flow
        Parity --> Flow
        Flow --> Selfcheck
    end

    Editor["Editor checkout"]:::external
    Mountain["Mountain - Maintain-owned Generated and Override tree"]:::external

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

---

## Model 🧩

The architecture chain is
`Fabric → Weave → Strand → Seep → Tile → Layer → Water → Splash`. The core model
is the `Fabric`: `Port` rows joined by directed `Wire` rows and selected into a
legal `Weave`. `Wafer` is the working row while developing; `Tile` is the
durable row written to the repository. `Seep` validates one crossing of a wire,
`Layer` wraps a tile in an onion chain, [`Water`][Water] 💧 is the repository,
and `Splash` is the process that diffs the gap, promotes tiles and runs one full
loop pass.

```mermaid
graph TB
    subgraph MODEL["Fabric model"]
        ROLE["Role - Surface, Boundary, Host, Capability"]
        PORT["Port - ID, Role, Transports, Techs, In, Out"]
        WIRE["Wire - From to To, Transports, Atoms, Cost"]
        WEAVE["Weave - ID, Selection"]
        FABRIC["Fabric - Port, Wire, Weave"]
        ROLE --> PORT
        PORT --> FABRIC
        WIRE --> FABRIC
        WEAVE --> FABRIC
    end

    subgraph UNIT["Unit rows"]
        WAFER["Wafer - working row"]
        TILE["Tile - durable row"]
        SEEP["Seep - one wire crossing"]
        LAYER["Layer - onion chain"]
        STATE["State - sixteen states"]
        STATE --> WAFER
        WAFER --> TILE
        LAYER --> TILE
    end

    subgraph RUNTIME["Runtime"]
        REPO["Repository - Water.redb + Tile projections"]
        SPLASH["Splash - Diff, Promote, Run"]
        FABRIC --> SPLASH
        SPLASH --> WAFER
        SPLASH --> REPO
        REPO --> TILE
        SEEP --> SPLASH
    end
```

### Fabric rows

| Row      | Fields                                                     | Meaning                                                            |
| -------- | ---------------------------------------------------------- | ------------------------------------------------------------------ |
| `Port`   | `ID`, `Role`, `Transports`, `Techs`, `In`, `Out`           | One in/out point: a surface, boundary, host or capability          |
| `Wire`   | `From`, `To`, `Transports`, `Atoms`, `Cost`                | A directed edge; `Cost` is an annotation, higher is more expensive |
| `Weave`  | `ID`, `Selection`                                          | One technology assignment per port; `R3` is the produced weave     |
| `Fabric` | `Port`, `Wire`, `Weave`                                    | The parsed, technology-agnostic graph                              |
| `Atom`   | `ID`, `Shape`, `Bytes`, `Direction` (`request` or `event`) | The unit of information crossing a wire                            |
| `Role`   | `Surface`, `Boundary`, `Host`, `Capability`                | Closed set of port roles                                           |

`Fabric::Legal` decides whether a transport may cross a wire: both endpoints
must exist and both must list the transport. `Fabric::Enumerate` validates a
technology selection into a legal `Weave`, refusing a missing port
(`Weave_Missing_Port`), an unknown technology (`Weave_Unknown_Tech`) or a wire
with no legal transport (`Weave_Illegal_Wire`). `Fabric::Strand` enumerates
every legal simple path between two ports, bounded by `MaxDepth`, shortest
first. `Fabric::Find` returns the first port with a matching id.

### Unit rows

| Row       | Fields                                                                                                                                                                | Meaning                                                               |
| --------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------- |
| `Wafer`   | `ID` (`<Route>/<Surface>`), `Route`, `Surface`, `Provider`, `Handler`, `To`, `Via`, `State`, `Parent`, `Depth`, `Flow`, `Owner`, `Evidence`, `Digest`                 | The development working row                                           |
| `Tile`    | The same fields as `Wafer`                                                                                                                                            | The durable row written to the repository                             |
| `Seep`    | `ID` (`seep:<From>/<To>`), `From`, `To`, `Transport`, `Abilities`, `Direction`, `Lossless`, `Idempotent`, `Bounded`, `Guarded`, `SkipHost`, `Flow`, `Depth`, `Digest` | One validated crossing of a wire                                      |
| `Layer`   | `ID`, `Tile`, `Kind`, `Handler`, `Precedence`, `When`, `State`, `Why`, `Digest`                                                                                       | One middleware row over a tile; `Precedence` is ascending and in tens |
| `Gap`     | `Port`, `Declared`, `Observed`, `Tested`, `Implemented`, `Class`                                                                                                      | One gap row; `Class` is `mechanical` or `semantic`                    |
| `Receipt` | `ID`, `Tile`, `Event`, `By`, `Why`, `Before`, `After`, `Evidence`, `Digest`                                                                                           | Evidence row of a transition                                          |

`Wafer::New` creates a row at `Unbound` with `Provider = "Upstream"` and
`Via = "InProcess"`. `Wafer::Clone` creates a child chip `<Base.ID>@<Depth>` on
re-entry and refuses `Depth == 0` or `Depth > MaxDepth` with `Depth_Exceeded`.
`Tile::From` copies the durable fields and re-seals `Digest` from the source
`Wafer`.

### Tile state machine

`State` is a closed set of sixteen states: `Unbound`, `Observed`, `Bound`,
`Active`, `Retired`, `Rollback`, `Proposed`, `Rejected`, `Blocked`, `Canary`,
`Partial`, `Shadow`, `Stale`, `Quarantined`, `Pinned`, `Archived`. `State::Str`
returns the PascalCase name and `State::From` parses an exact, case-sensitive
name.

| State         | Event        | Next state    |
| ------------- | ------------ | ------------- |
| `Unbound`     | `Admit`      | `Bound`       |
| `Unbound`     | `Observe`    | `Observed`    |
| `Unbound`     | `Propose`    | `Proposed`    |
| `Observed`    | `Bind`       | `Bound`       |
| `Observed`    | `Reject`     | `Rejected`    |
| `Proposed`    | `Admit`      | `Bound`       |
| `Proposed`    | `Reject`     | `Rejected`    |
| `Proposed`    | `Block`      | `Blocked`     |
| `Blocked`     | `Admit`      | `Bound`       |
| `Bound`       | `Activate`   | `Active`      |
| `Bound`       | `Canary`     | `Canary`      |
| `Bound`       | `Partial`    | `Partial`     |
| `Canary`      | `Activate`   | `Active`      |
| `Canary`      | `Rollback`   | `Rollback`    |
| `Partial`     | `Activate`   | `Active`      |
| `Active`      | `Retire`     | `Retired`     |
| `Active`      | `Rollback`   | `Rollback`    |
| `Active`      | `Stale`      | `Stale`       |
| `Active`      | `Quarantine` | `Quarantined` |
| `Active`      | `Pin`        | `Pinned`      |
| `Active`      | `Shadow`     | `Shadow`      |
| `Stale`       | `Observe`    | `Observed`    |
| `Quarantined` | `Rollback`   | `Rollback`    |
| `Quarantined` | `Activate`   | `Active`      |
| `Retired`     | `Rollback`   | `Rollback`    |
| `Retired`     | `Archive`    | `Archived`    |
| `Rollback`    | `Activate`   | `Active`      |
| `Pinned`      | `Retire`     | `Retired`     |

Any other `(state, event)` pair is refused with `Refused: <state> ...` by
`Wafer::Transition::Fn`, which appends `<Event>:<Why>` to `Evidence` and
re-seals `Digest`. `Wafer::Transition::Digest_Of::Fn` seals `ID`, `Route`,
`Surface`, `Provider`, `Handler`, `To`, `Via`, `State`, `Owner` and `Depth`;
`Evidence`, `Parent` and `Flow` are outside the seal.

### Repository and Splash

`Repository` maps a row key to a path, writes a tile to the redb `Tile` table
and to its projection file, and merges rows by digest. `Repository::Path::Fn`
returns `Target/Tile/<Route>/<slug(Surface)>.json`; a clone row adds `@<Depth>`;
a receipt path is `Target/receipts/<slug(ID)>.json`. `Repository::Merge::Fn`
applies the CRDT rule: no current value writes, matching digests are a no-op,
and differing digests are refused as `Digest_Conflict`. `Repository::Database`
opens or creates `Target/Water.redb` and caches one root per process.
`Repository::Table` defines the `Tile` table keyed by `<Route>/<Surface>` and
the `Receipt` table keyed by `receipt:<id>`.

`Splash::Diff::Fn` unions `Declared`, `Observed`, `Tested` and `Implemented` and
emits one `Gap` row for each port absent from `Implemented` and present in at
least one of the other three. It classifies `Node/*` and `ExtHostRPC/*` as
`mechanical` and everything else as `semantic`. `Splash::Promote::Fn` moves a
tile to `Active` through `Bind` and `Activate`, appends evidence and returns a
receipt. `Splash::Run::Fn` is one full pass: fold events into profiles, load
promoter rules, diff declared surface ports against observed event ports, walk
events, clone on re-entry (maximum depth 8), promote `mechanical` and
`passthrough` rows, add the fixed `Middleware` (precedence 5) and `Guard`
(precedence 10) layers to the first wafer, validate the chain, convert wafers to
tiles, write tiles and receipt digest files, and report counts plus a digest
over `Tile|Active|Clone|Gap|Profile|Receipt`.

---

## Forward Pipeline (retired) ➡️

Historically, Forward turned the `VS Code` declaration into the generated rows
[Mountain][Mountain] ⛰️ compiles. The fixpoint driver ran the stages in this
order: schema → `Core::Surface::Artifact::Table::Fn` → surface → map → emit → UI
scenarios → coverage → reverse → parity. Generation is retired (2026-12-29):
Maintain Codegen Surface/Protocol/LanguageFeatureSurface own the generated
trees, and the Water `Surface` and `Emit` crates are deleted.

```mermaid
graph LR
    EDITOR["Editor checkout"] --> SCHEMA["Schema - Schema.json, Protocol.json"]
    SCHEMA --> TABLE["Core::Surface::Artifact::Table - SurfaceTable"]
    SCHEMA --> SURFACE["Surface - FeatureSurface map (retired)"]
    COMMON["Common ProviderType"] --> SURFACE
    SURFACE --> GENERATED["Generated/Surface - FeatureSurface artifacts (historical)"]
    TABLE --> MAP["Map - exact rows"]
    DICTIONARY["Dictionary.json"] --> MAP
    MAP --> EMIT["Emit - Mountain, Vine, Cocoon trees (retired)"]
    GENERATED --> EMIT
    SHORTCUTS["Shortcuts.json"] --> EMIT
    ROUTESTATE["RouteState.json"] --> EMIT
    EMIT --> MOUNTAIN["Mountain Generated and Override (Maintain-owned today)"]
    EMIT --> VINE["Vine Generated (Maintain-owned today)"]
    EMIT --> COCOON["Cocoon Generated (retired; MainThreadProtocol.ts is Maintain-owned)"]
    SCHEMA --> POLICY["Policy - Policy.json"]
    POLICY --> CORROBORATE["Corroborate - test spans"]
```

### Schema and the Fabric

`Water Schema` reads the Editor's `languageFeatures.ts` and
`extHost.api.impl.ts` and writes `Target/Schema.json`. `Water VSCode` parses the
`VS Code` repository into a `Fabric` and writes `Fabric.json`,
`Dictionary.json`, `Protocol.json`, `Promoter.json`, `Parameters.json`,
`UI.json` and one tile. `VSCode::Parse::Fn` prefers [Rest][Rest] ⛱️'s declared
fact tables under `<Rest>/Generated/Fact/` (`vscode-dts.json`,
`vscode-protocol.json`, `vscode-schema.json`) when all three are present and
falls back to the OXC parse of `vscode.d.ts`, `extHost.protocol.ts`,
`languageFeatures.ts` and `extHost.api.impl.ts`. It builds `Port` and `Wire`
rows for each `VSCodeAPI/<Namespace>/<Name>` and `ExtHostRPC/<Shape>` surface,
wired to `Boundary/RPCProtocol → Host/ExtHost → Capability/OS`, plus
`Node/<builtin>` surfaces for the fixed builtin list, and produces one weave
`R3`.

### Surface identity and FeatureSurface

`Core::Surface` is the single identity owner in the surviving research `Core`
crate. It derives exact schema surfaces (`Declared`, `Callable`, `Fields`,
`Symbols`, `API`), extracts dictionary surfaces, computes aliases, normalizes
observed names 1:1 and gates emitted identifiers. Normalization matches exact
names or final `/` segments only; there is no fuzzy or case-insensitive
matching.

Historically, `Surface::Surface::Fn::Fn` parsed the `ProviderType::Enum`
variants from
`<Common>/Configuration/Source/LanguageFeature/DTO/ProviderType.rs` and the
`VS Code` schema, derived the field-to-`VSCodeAPI/languages/<method>` map, gated
it and wrote the typed `Target/Generated/Surface/<Interface>.rs` projection.
`Variant_Fields::Fn` mapped all 32 provider variants, including
`DocumentRangeSemanticTokens`, `NewSymbolNames` and `StructuralDiff`. The
generated artifact base name and function name come from the parsed schema
interface; the checked-in result is
`<Mountain>/Configuration/Generated/Surface/ILanguageFeaturesService.rs` with 32
provider keys and `Provide_Method` / `Prepare_Method` tables derived from
`ExtHostLanguageFeaturesShape`. The Water `Surface` crate is retired and
deleted; Maintain Codegen LanguageFeatureSurface now owns this map and file.

`Core::Surface::Artifact::Table::Fn` reads `Schema.json` and `Dictionary.json`,
unions observed surfaces from Coverage, drops non-canonical bare names and
writes `Target/SurfaceTable.json`, `Target/SurfaceTable.rs` and
`Target/SurfaceTable.ts` from one row set in sorted `id` order (historical
output; `Target/` is deleted). The three tables carry identical `id`, `surface`,
`kind`, `namespace`, `name`, `declared` and `observed` values.

### Map and Emit

`Map::Map::Fn` is a surviving research crate: it reads the deduplicated surfaces
from `Dictionary.json`, unions observed surfaces from Coverage, retains
canonical names and writes one exact row per surface to
`Target/Map/Mountain.json` with `candidate` and `surface` equal to the surface,
`tile` as `Mountain/<surface>`, `match` as `exact` and `score` as `1`. It never
scans [Mountain][Mountain] ⛰️ sources and never performs fuzzy matching.

Historically, `Emit::Emit::Fn` read `Target/Map/Mountain.json`,
`Dictionary.json`, `Shortcuts.json`, `Protocol.json` and the R2P2 ledger
(`RouteState.json` or `Target/RouteState.json`). Before any write it validated
every selected map row and authored override row against the dictionary,
validated `Protocol.json` and `Overrides.rs`, and required every destination
surface to be a corroborated `ProductTile` with `Corroborated` and `Gate` in the
ledger. It then wrote the [Mountain][Mountain] ⛰️ generated tree, the
Override/Surface mirror, the [Vine][Vine] 🌿 generated tree and the
[Cocoon][Cocoon] 🦋 generated tree. Water Emit is deleted; see the historical
[Generated Trees](#generated-trees) contract and the Maintain Codegen owners.

Historically, `Emit::Emit::Fn` also read `Shortcuts.json` and promoted matching
generated rows to `Provider = "Native"`; `Surfaces::NATIVE` recorded each
shortcut's `(Surface, Kind, Args, Result)` sorted by `Surface` then `Args`.
Authored override rows were never merged into the generated table: the generated
table kept `State = "ProductTile"` and override precedence lived in the separate
override mirror, which [Mountain][Mountain] ⛰️ prefers under `Surface_Override`.

### Policy

`Policy::Policy::Fn` parses `extHost*.ts` modules, protocol channels and command
registrations, computes each surface's callee closure, matches reachable host
channels against protocol signatures with rules as data, applies the
fire-and-forget `Interactive` to `Notify` downgrade, adds declared
`ExtHostRPC/<Shape>` and `Node/<builtin>` rows, and writes `Target/Policy.json`.
It records effect and strategy policy, observed stack evidence from
`Target/Harness/Events.json`, a closure digest and `Policy::Corroborate` rows
from `VS Code` test files with exact byte/line/column spans. Static analysis is
the limit: dynamic dispatch and computed names may stay unresolved in the
recorded graph rather than failing the run.

### Flow, revisions and docs

Historically `Flow::Flow::Entry::Fn` ran passes until the digest repeated or
`MaxPasses` (default 8) was reached and wrote `Target/Flow.json`. Each pass ran
schema, surface table, surface, map, emit (retired), UI scenarios, coverage,
reverse and parity; with `--Live` or `WATER_FLOW_LIVE=1`, the harness ran inside
the pass and coverage, reverse and parity ran again against the fresh
`Target/Harness/Events.json`. `Flow::Flow::Revision` records `FileSHA`,
`ParserVersion`, `ModelRevision` and surface fingerprints in
`Target/revisions/Latest.json` and `<FileSHA>.json`; resume and diff report
added, removed and changed surfaces. `Flow::Flow::Docs` writes
`Target/Docs/GOALS.md` from flow, coverage, parity and receipt numbers; its text
is numbers-only by contract. The `Flow` research crate survives in the archive;
its `emit` stage is retired with the deleted Emit crate and `Target/` is gone.

---

## Reverse Pipeline ⬅️

Reverse observes a live server and turns the recorded calls into normalized
ledger evidence.

```mermaid
graph LR
    EDITOR["Editor checkout"] --> ENV["Environment - production"]
    ENV --> SERVER["Rest server build or reuse"]
    SERVER --> NODE["node --inspect + extension host"]
    NODE --> EXT["Synthetic water-probe extension"]
    EXT --> PROBE["probe.node - Addon"]
    PROBE --> EVENTS["Events - ring, journal, live socket"]
    EVENTS --> DRAIN["Shock - drain"]
    DRAIN --> HARNESS["Harness - Events.json, Events.redb"]
    HARNESS --> REVERSE["Reverse - Reverse.json + stubs"]
    REVERSE --> PARITY["Parity - Parity.json, Replay.json"]
    SCHEMA["Schema.json"] --> REVERSE
    SCHEMA --> PARITY
    POLICY["Policy.json"] --> PARITY
    DICTIONARY["Dictionary.json"] --> REVERSE
```

### Harness

`Harness::Harness::Fn(Editor, WaterDir, Port)` composes the live run in order:
argument validation, an ephemeral `production` environment, a [Rest][Rest] ⛱️
server build or reuse, optional synthetic extension materialisation, node launch
under the inspector, the extension-host connection handshake, inspector
resolution/attach/switch for the main and extension-host targets, activation of
the synthetic extension, drain, child cleanup and log capture into
`Target/Harness/`. `Supervisor` owns the order and the cleanup guarantee:
`Child::Guard` kills the whole process group and reaps on `Stop` and in `Drop`.
The run writes `Target/Harness/Events.json` and `Target/Harness/Events.redb`.

The synthetic `water-probe` extension is built from `Extension.ts` (compiled by
[Rest][Rest] ⛱️), `Dictionary.json` and `Policy.json`. It builds strategy maps
(`FuzzSkip`, `Fuzzable`, `Mock`, `Sandbox`), generated argument samples from
`API.json`, schema-derived `languages.register*Provider` call sites and
deterministic sequential fuzz, UI drive and synthetic execution in selection
order.

### Probe and Events

`Addon` is a napi-rs `cdylib` (`probe.node`) in the research archive.
Historically it compiled `Addon/Probe.ts` with `Compile::Probe!` at build time;
that proc macro moved to `Element/Maintain/Compile` as `Compile::Template!` (the
unused `Probe` macro was removed), and the archive is excluded from the
workspace. through `globalThis.__WaterParams` and delegates the store to
`globalThis.__WaterNative` (`record`, `drain`, `arm`, `armed`, `open`, `flush`,
plus `uv_handles` and `uv_snapshot`). The probe wraps `vscode` (Proxy), Node
builtins, `RPCProtocol._remoteCall` and `child_process`, tracks the stack with
`AsyncLocalStorage`, records re-entry and forwards child events over
`process.send`.

Events live in Rust memory in a ring bounded by `WATER_MAX_EVENTS`
(`Events::Ring::Store`). `Events::Ledger::Durable::Store` adds an append-only
journal with bbtree tables over it, exposed through the `Open` and `Flush` napi
exports and the `WATER_EVENTS_SOCK` live socket line protocol. With
`WATER_HOOKS=libuv` and `WATER_ARMED=1`, `Probe.ts` wraps the Node native
bindings (`fs`, `spawn_sync`, `process_wrap`, `pipe_wrap`, `tcp_wrap`) and
records one bounded handle snapshot through `uv_snapshot`. `Events::Parameters`
derives the parameter set from the environment (`WATER_MAX_DEPTH`,
`WATER_MAX_EVENTS`, `WATER_FLOW`, `WATER_SURFACES`, `WATER_HOOKS`,
`WATER_WEAVE`).

### Shock

`Shock` is Splash reversed: an external client resolves `webSocketDebuggerUrl`
from `/json/list`, connects the inspector WebSocket, loads the addon in the
target through `createRequire`, and drains events through `Runtime.evaluate`.
One file per concept covers resolve, parse, connect, send text/pong, read text,
request, evaluate, call, attach, drain, multi-target, multi-drain, switch and
failure encoding. Per-target failures in a multi-target batch are encoded per
target and do not abort the batch.

### Reverse normalization and parity

`Reverse::Reverse::Fn::Fn` is a surviving research crate in the archive. It
reads `Schema.json`, `Dictionary.json` surfaces, the drained events
(`Target/Harness/Events.json`, else `Target/Events.json`) and
`Target/Map/Mountain.json`, normalizes every observed port 1:1 against schema
declared names first and dictionary-only surfaces second, and writes
`Target/Reverse.json`. Historically it also wrote one [Mountain][Mountain] ⛰️
stub per declared schema surface under `Target/Reverse/Mountain/Generated/` plus
`Module.rs` and `Matrix.rs`; that stub layout is retired (no product tree
consumes it, and `Element/Water/Target/` is deleted) even though the research
crate still models the artifact list under its `<WaterDir>` output directory. It
classifies each surface as `observed`, `emitted`, `declared_only` or
`unmatched`; dictionary-only surfaces are listed under `dictionary_only` and get
no stub. The stub traits and modules are named by the exact surface name, so a
surface that is not a valid Rust identifier is refused rather than escaped.

`Parity::Parity::Fn::Fn` replays the recorded harness events against the
declared surface set and writes `Target/Parity.json`, `Target/Replay.json` and
`Target/receipts/Parity.json`. The declared set is schema callable methods union
distinct dictionary surfaces; dictionary surfaces whose final `/` segment names
a schema callable method are aliases and are reported separately, and interface
fields are registry slots counted as `fields`. Each declared surface is
`unexercised` when no event was recorded, `observed` when at least one was, and
`match` / `expected` / `mismatch` through classification. A real mismatch is an
event with `Error: true` whose `Flow` is not an expected failure (`fuzz/fail`,
`ui/fail`, `synthetic/fail`, or any `Flow` containing `/fail`), or duplicate
call records for the same surface and `ArgsBytes` that disagree on
`ResultBytes`.

`Parity.json` and its receipt carry comparison metadata from
`Hosted::Comparison::Pair`: `reference` names the pinned `VS Code` reference,
`candidate` names the emitted Rust candidate, `independent` and `feasible`
record whether an independent comparison was performed, `proven` is
`independent && feasible`, and `status` is `Proven` only when proven, else
`Not_Proven`. `Parity.json` has no `replay` block; the recorded replay is
`Target/Replay.json` with `basis`, `classes`, `counts` and `diffs`.
`Parity::Shortcuts` proposes recorded-deterministic `Provider: Native` shortcuts
into `Target/Shortcuts.json`, and `Emit` promotes those rows into
`Surfaces::NATIVE`.

`Parity::Differential` replays a deterministic seeded sample of recorded calls
against the recorded upstream outcome and the generated tile dispatch model,
diffs results, errors and chains, and writes
`Target/receipts/Differential.json`. Its recorded upstream is
`Target/Harness/Events.json`, its tiles are the generated `Surfaces.rs` dispatch
model, and its chains compare recorded stack head and generated tile route only;
a live upstream-versus-tiles differential is not claimed.

`Parity::Oracle` scans the vendored `VS Code` tree's
`src/vs/workbench/api/test/**` through `Policy::Scenario`, `Policy::Corroborate`
and `Policy::Test_Source`, digests every test source file, summarizes
`Target/diagnostics.json` and the optional `Target/OracleExecution.json`, and
writes byte-identical `Target/Oracle.json` and `Target/receipts/Oracle.json`.
The receipt encodes the bounded Oracle policy (`mode: bounded-mocha-subset`,
`subset.scope: src/vs/workbench/api/test/common/**`,
`fullSuite.supported: false`). Full `VS Code` test-suite execution requires the
Editor `node_modules`, `pnpm` and the mocha/electron harness and is not claimed.

### Two kinds of parity

| Parity                           | Definition                                                                                                                                                                            | Evidence                                                                                          |
| -------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------- |
| Structural / coverage / identity | The `Coverage.json` route partition: `declared = observed union policySkipped union unobservable union control union gap`, with `gap == 0`, `policyMissing == 0` and `unmatched == 0` | `Target/Coverage.json`, `Coverage::Coverage::Gate::Check::Fn`, `Water Route`, `Selfcheck` `route` |
| Behavioural                      | The same call and arguments produce the same result, error, chain and state as the pinned `VS Code` service                                                                           | `Target/Replay.json`, `Target/Parity.json`, `Target/Shortcuts.json`, `Differential`, `Oracle`     |

Behavioural parity needs an independent reference (pinned `VS Code`) and a
candidate (emitted Rust or a live consumer). Receipts that cannot name their
reference and candidate cannot claim parity. `Replay.json`, `Parity.json`,
`Shortcuts.json`, `Differential` and `Oracle` are recorded/behavioural evidence,
not the structural partition.

---

## Reconcile Loop 🔄

```mermaid
graph LR
    SCHEMA["Schema.json"] --> COVERAGE["Coverage - declared, emitted, observed, gap"]
    DICT["Dictionary.json"] --> COVERAGE
    MAP["Map/Mountain.json"] --> COVERAGE
    GENERATED["Generated/Surface"] --> COVERAGE
    EVENTS["Harness/Events.json"] --> COVERAGE
    POLICY["Policy.json"] --> COVERAGE
    UNOBS["Unobservable.json"] --> COVERAGE
    COVERAGE --> ROUTE["Route gate - gap 0, policyMissing 0, unmatched 0"]
    ROUTE --> ROUTESTATE["RouteState - corroborated ProductTile"]
    CORROB["Corroboration.json"] --> ROUTESTATE
    ROUTESTATE --> EMITGATE["Emit gate - ProductTile + Corroborated + Gate"]
    EMITGATE --> EMIT["Emit - generated trees"]
    COVERAGE --> REVERSE["Reverse"]
    REVERSE --> PARITY["Parity"]
    EVENTS --> PARITY
    PARITY --> FLOW["Flow - fixpoint digest"]
    REVERSE --> FLOW
    COVERAGE --> FLOW
    FLOW --> SELFCHECK["Selfcheck - 13 gates"]
    SELFCHECK --> DOCS["Docs - GOALS.md"]
```

### Coverage

`Coverage::Coverage::Fn(WaterDir, Editor)` writes `Target/Coverage.json` with
sorted, deduplicated sets. `declared` is schema declared surfaces union every
dictionary surface; `emitted` is the exact map rows plus JSON keys, string
values and `.rs` stems under `Target/Generated/Surface/**`; `observed` is
normalized ports from `Target/Harness/Events.json` (else `Target/Events.json`)
or tile receipt `Surface` values under `Target/Tile/`. Every set is a
`BTreeSet`, so the output is deterministic.

The route partition classifies every route-declared surface exactly once into
`observed`, `policySkipped`, `unobservable`, `control` or `gap`:

```text
declared = observed ∪ policySkipped ∪ unobservable ∪ control ∪ gap
```

The route-declared set comes from `Dictionary.json` surfaces, `Protocol.json`
shapes as `ExtHostRPC/<Shape>`, and schema namespace methods and exported API
functions as `VSCodeAPI/<ns>/<name>`. `route/policyMissing` is every
route-declared surface absent from `Policy.json` `surfaces[].Surface`, excluding
`control` and `policySkipped`. Optional `Target/Unobservable.json` rows
(`{Surface, Witness}`) move a route-declared surface into `route/unobservable`
and out of `route/gap`. `Coverage::Coverage::Gate::Check::Fn` is the hard route
gate: it succeeds only when `route/gap`, `route/policyMissing` and `unmatched`
are empty.

### RouteState and corroboration

`Flow::RouteState::Fn::Fn` reads the `Coverage.json` route partition,
`Policy.json` surfaces, optional `Unobservable.json` witnesses, optional
`Corroboration.json` rows (`{Surface, Sources, Independent, Agree, Witness}`)
and any existing `RouteState.json` promotions and demotions. It writes
deterministic `Target/RouteState.json` with schema `RouteState/0.0.1`, carrying
`basis`, `inputs`, `counts`, `states`, `surfaces`, `classifications`,
`corroboration`, `witnesses`, `policyMissing`, `unmatched`, `promotions` and
`demotions`.

Route-observed rows with `Independent: true`, `Agree: true` and non-empty
`Sources` become `Corroborated`; observed rows with `Agree: false` become `Gap`
with classification `Disagreement` and the corroboration `Witness`; observed
rows with `Independent: false` stay `Observed`; classified rows stay
`Classified`. Malformed rows (empty `Surface`/`Sources`/`Witness`, non-boolean
`Independent`/`Agree`, duplicate `Surface`) are refused. `RouteState::Fn::Fn`
preserves an existing promoted `ProductTile` row only while the surface is still
corroborated (`Independent && Agree`, route observed and not in route `gap`) and
the existing row carries `Corroborated: true`, `Gate: true`, `Product: true` and
a non-`DriverCandidate` `From`; a lost-corroboration rebuild is refused as
`ProductTile_Corroboration_Lost` without rewriting the ledger.
`Flow::RouteState::Check::Fn` validates row/state/count consistency,
corroboration evidence/counts and the product boundary. `Promote` refuses
`DriverCandidate -> ProductTile` and requires corroboration plus gate; `Demote`
returns stale rows to `Gap`; `Emits_Product` is true only for `ProductTile`.

### Emit gate and product boundary (retired)

Historically, `Emit::Gate::Require::Fn` read `RouteState.json` (or
`Target/RouteState.json`) before any write and required schema
`RouteState/0.0.1`. Every selected surface, every authored override row, every
shared surface-table row and every shared policy/shortcut table row was filtered
to the ledger's `ProductTile` set; every [Cocoon][Cocoon] 🦋 protocol surface
was requested unfiltered. A missing ledger refused as `RouteState_Missing`, an
invalid one as `RouteState_Invalid:<reason>`, and any non-product requested
surface as
`Emit refused: Non_Product_Surface: total=<n> product=<n> refused=<n> sample=<first five sorted surfaces>`.
`Emit` never promoted rows; it filtered source-derived rows to the product set
so `DriverCandidate`, `Classified`, `Observed`, unobservable and policy-skipped
surfaces never reached the product tree. The Emit crate and this gate are
retired (deleted 2026-12-29).

### Selfcheck

`Flow::Selfcheck::Fn::Fn(WaterDir)` runs thirteen gates in fixed order and
writes `Target/Selfcheck.json`:

| Gate                  | Check                                                                                                                                         |
| --------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| `coverage`            | Recomputes `Coverage.json`.                                                                                                                   |
| `route`               | `Coverage::Coverage::Gate::Check::Fn`: `route/gap == 0`, `route/policyMissing == 0`, `unmatched == 0`.                                        |
| `route_state`         | `Flow::RouteState::Check::Fn`: R2P2 ledger invariants, corroboration evidence and product boundary.                                           |
| `reverse`             | Runs `Reverse` and checks `Reverse.json`.                                                                                                     |
| `reverse_determinism` | Runs `Reverse` twice and compares raw bytes.                                                                                                  |
| `parity`              | Runs `Parity` and checks `Parity.json`.                                                                                                       |
| `parity_determinism`  | Runs `Parity` twice and compares raw bytes.                                                                                                   |
| `naming`              | Emitted identifiers and exact map rows are present in `Schema.json` or `Dictionary.json`; `Surface` gate and `Core::Surface::Name::Gate_All`. |
| `fixture_round_trip`  | Regenerates the two TypeScript fixtures from `Schema.json` and reparses them; interfaces and methods must equal the stored model.             |
| `fixture_determinism` | Two fixture renders are byte-identical.                                                                                                       |
| `policy`              | `Policy.json` exists.                                                                                                                         |
| `receipts`            | `Target/receipts/` exists and holds at least one file.                                                                                        |
| `tests`               | Runs `cargo test --no-fail-fast` for every [Water][Water] 💧 workspace crate and sums the pass/fail counts.                                    |

A failing gate is recorded as `ok: false` with its error as `detail` while the
sweep continues; `ok` is true only when every check passes. The CLI exits 0 when
`ok` is true and 1 otherwise. `WATER_SELFCHECK_TESTS` guards against recursive
selfcheck runs.

---

## Generated Trees 🏭

> [!CAUTION] **Historical section.** Water generation is retired (2026-12-29)
> and `Element/Water/Emit/` is deleted. Maintain Codegen Surface, Maintain
> Codegen Protocol and Maintain Codegen LanguageFeatureSurface own the current
> generated trees (and Maintain Codegen MainThreadProtocol owns
> `MainThreadProtocol.ts`). This section records the historical `Water Emit`
> contract and its frozen migration baseline; it is not a current write path.

Historically, `Emit::Tree::Rows::Fn()` declared the owner, Element-relative
paths and Cargo features for every tree [Water][Water] 💧 wrote. Generated files
were never hand-edited; each tree compiled only behind its named feature, and
authored overrides won over generated rows for the same surface.

> [!IMPORTANT]
>
> Historical contract: generated files were written by `Water Emit`; never
> hand-edit them. [Water][Water] 💧's writes into sibling Element trees were
> limited to the generated and override roots declared by `Emit::Tree`.

| Element                 | Historical owner      | Historical generated root                     | Historical override root                     | Features                                |
| ----------------------- | --------------------- | --------------------------------------------- | -------------------------------------------- | --------------------------------------- |
| [Cocoon][Cocoon] 🦋      | [Water][Water] 💧 Emit | `<Cocoon>/Configuration/Generated/`           | -                                            | `Surface_Generated`                     |
| [Mountain][Mountain] ⛰️ | [Water][Water] 💧 Emit | `<Mountain>/Configuration/Generated/Surface/` | `<Mountain>/Configuration/Override/Surface/` | `Surface_Generated`, `Surface_Override` |
| [Vine][Vine] 🌿          | [Water][Water] 💧 Emit | `<Vine>/Configuration/Generated/`             | -                                            | `Surface_Generated`                     |

The Cocoon row is historical only: by retirement Water Emit wrote no Cocoon
generated tree; Maintain Codegen MainThreadProtocol owns
`Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts`.

### [Mountain][Mountain] ⛰️ generated tree

At Water Emit retirement the frozen Mountain generated tree carried 409 `.rs`
files (the incremental emit state was typed rows in `Target/Knowledge.redb`, not
a file in the tree). It held 402 surface rows (28 `Native` / 374 `Passthrough`)
and 28 `NATIVE` handlers, plus 402 per-surface tile modules: 172 in the
`ExtHostRPC` namespace, 7 in `Node` and 223 in `VSCodeAPI`.

Today Maintain Codegen Surface/Protocol/LanguageFeatureSurface own the
checked-in `Element/Mountain/Configuration/Generated/Surface/` tree: 5 `.rs`
files (`Contract.rs`, `Surfaces.rs`, `RPC.rs`, `Module.rs`,
`ILanguageFeaturesService.rs`), 403 surface rows (28 `Native` / 375
`Passthrough`) and 28 `NATIVE` handlers. The per-surface tile modules,
`Matrix.rs` and `Route.rs` are retired.

| Historical file (under `<Mountain>/Configuration/Generated/Surface/`) | Historical role                                                                                                                                                                                                                                             |
| --------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Surfaces.rs`                                                         | Sorted `Row` table `SURFACES` (`Surface`, `Tile`, `Match`, `Provider`, `State`) and the sorted `NATIVE` handler table `(Surface, Kind, Args, Result)`. Maintain Codegen Surface writes this file today.                                                     |
| `Contract.rs`                                                         | Generic `Surface` trait (`TILE`, `SURFACE`, `Handle`) and `Registry` (`TABLE`, `Find`, `Native`, `Handle`) dispatching on `Provider`/`State` and `NATIVE`. Maintain Codegen Surface writes this file today.                                                 |
| `<Surface>.rs`                                                        | Retired thin generated tile module with `TILE`, `SURFACE`, `MATCH` and a `Default` implementation returning `Passthrough:<surface>`.                                                                                                                        |
| `Module.rs`                                                           | `#[path]` index of `Contract`, `Surfaces`, every surface module, and `RPC` and `Route` when those files were emitted. Maintain Codegen Surface now writes a slim index of `Contract`, `Surfaces` and `RPC`.                                                 |
| `Matrix.rs`                                                           | Retired tile table `(tile, surface, match)`.                                                                                                                                                                                                                |
| `RPC.rs`                                                              | Emitted when resolved rows included any `ExtHostRPC/<Shape>` surface: 172 handler rows, 1037 method rows, 565 `MainThread*Shape` dispatch rows and 3 gap rows, each table with its own digest and lookup. Maintain Codegen Protocol writes this file today. |
| `Route.rs`                                                            | Retired generated product route table sorted by `ID`: 176 rows (4 `Route`, 120 `Combination`, 39 `Profile`, 13 `Overlay`).                                                                                                                                  |
| `ILanguageFeaturesService.rs`                                         | Typed FeatureSurface map from `Surface`: 32 provider variants, `Provide_Method` and `Prepare_Method` tables (no JSON mirror). Maintain Codegen LanguageFeatureSurface writes this file today.                                                               |

The `Registry::Handle` contract is: `Native` replays through `NATIVE` and
returns `Ok(result)`, `Err("Native_Miss")` or `Err("Native_Ambiguous")`; `Relay`
returns `Err("Relay:<surface>")`; `Discard` returns `Ok("")`; the default
`Passthrough` returns `Err("Passthrough:<surface>")`; an unknown surface returns
`Err("Unknown_Surface:<name>")`.

### Generation freeze and retirement

Water generation was frozen while [Maintain][Maintain] took over the generated
trees: the CLI refused `Emit` without `--Check`, `Flow` and `Harness` before
dispatch (`Configuration/Source/CLI/Freeze.rs`), so `Element/Water/Target/**`
ledgers and the committed generated trees stayed read-only until the pipeline
was deleted on 2026-12-29. `Emit --Check` and `Selfcheck` were the read-only
gate paths until Maintain retired the Water gates. The frozen migration baseline
was: 409 [Mountain][Mountain] `.rs` files; `RPC.rs` 172 handlers / 1037 methods
/ 565 dispatch rows / 3 gaps; `Route.rs` 176 rows (4 `Route`, 120 `Combination`,
39 `Profile`, 13 `Overlay`); [Cocoon][Cocoon] 89 shapes / 565 methods;
[Vine][Vine] 172 handler rows / 172 proto RPCs (the proto shape set equals the
RPC handler shape set).

### Override/Surface overlay

Historically, authored override files lived under `Override/Surface/` in the
[Water][Water] 💧 Element: `Overrides.rs` held the override rows, `README.md`
documented the overlay, and authored override tile `.rs` files lived beside
them. `Emit` copied authored override `.rs` files (excluding `Module.rs`,
`Matrix.rs`, `Overrides.rs`, `Surfaces.rs` and `.json`) into
`<Mountain>/Configuration/Override/Surface/`, parsed `Overrides.rs` with `syn`,
validated every row surface against the dictionary and emitted the sorted
`<Mountain>/Configuration/Override/Surface/Surfaces.rs` mirror (`Row` +
`SURFACES`, default `State = "Override"`). Omitted fields inherited the
generated map row when present; otherwise `Tile = "Mountain/<Surface>"`,
`Match = "override"`, `Provider = "Passthrough"` (or `Native` when a shortcut
existed) and `State = "Override"`. The historical override `Module.rs` indexed
`Surfaces` first plus one module per authored override `.rs` file; the
historical override `Matrix.rs` listed one `(Tile, Surface, Match)` row per
authored override file. Those `Module.rs`/`Matrix.rs` outputs and the Water
`Override/Surface/` tree are retired and deleted.

At retirement the override tree carried 195 rows (108 `Discard` / 46 `Native` /
41 `Relay`), the `Surfaces.rs` mirror, `Module.rs`, `Matrix.rs` and the copy of
`Override/Surface/VSCodeAPI/languages/registerDefinitionProvider.rs`. Today
Maintain Codegen Surface owns the typed authored policy and writes only
`Element/Mountain/Configuration/Override/Surface/Surfaces.rs` with the same 195
rows (108 `Discard` / 46 `Native` / 41 `Relay`). The generated `Surfaces.rs`
table keeps one `ProductTile` row per selected surface and is not rewritten by
overrides; [Mountain][Mountain] ⛰️'s `ProviderLookup` prefers the override table
under `Surface_Override`, then falls back to the generated table.

### [Vine][Vine] 🌿 generated tree

Historically, when a sibling `<Vine>` directory existed, `Emit` wrote the same
RPC rows and digest to `<Vine>/Configuration/Generated/RPC.rs`, `Module.rs` and
`Protocol.proto` (3 generated files); Maintain Codegen Protocol now owns this
tree. `RPC.rs` carries 172 sorted `Handler` rows (`Surface`, `Shape`, `Side`,
`Tile`, `Match`, `Provider`, `State`) with `DIGEST`, `COUNT`, `HANDLERS`, `Find`
and `Known`; the digest equals [Mountain][Mountain] ⛰️'s
`Generated::RPC::DIGEST` for the same rows. `Protocol.proto` is a deterministic
proto3 `ExtHostRPC` service with one method per `ExtHostRPC/<Shape>` row (172
RPCs), sorted by shape. `Module.rs` indexes the generated `RPC` module.

### [Cocoon][Cocoon] 🦋 generated table

Water Emit no longer wrote a Cocoon generated tree before it was deleted:
`Configuration/Generated` carried no `MainContext.ts`. Cocoon's generated
protocol table is owned by Maintain Codegen MainThreadProtocol at
`Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts`: `MainThreadMethodRows`
is the sole method/ownership/wire inventory (565 methods), `MainThreadShapeRows`
carries all 89 upstream `MainThread*` shape metadata rows (including the three
method-less shapes, with `Corroborated`, `Product`, `Shape`, `State` and
`Surface`), and `MainThreadProtocolDigest` is the SHA-256 over the 565 canonical
method rows. Cocoon's authored `Source/Protocol/MainContext/Inventory.ts`
derives `MAIN_CONTEXT_ROWS`, `MAIN_CONTEXT_METHODS`, `MAIN_CONTEXT_COUNT`,
`METHOD_COUNT`, `RELAY_COUNT`, `UPSTREAM_COUNT`, `MAIN_CONTEXT_BY_SURFACE`,
`Find_Shape`, `MAIN_CONTEXT_METHOD_BY_KEY`, `Find_Method` and `DIGEST` from that
module alone. Each derived method row carries `Surface`, `Shape`, `Method`,
`Kind: "Relay"` and `Evidence = Rest:extHost.protocol:<Surface>/<Method>`; no
probe-observed keys are emitted.

### Shared TypeScript surface tree

Historically, `Emit/Source/Surface/SurfaceTree/Write_Element.rs` wrote a shared
per-Element TypeScript surface tree (`SurfaceTable.ts`, `Module.ts`, and the
optional `Policy.ts`, `Shortcuts.ts`, `UI.ts`, `Protocol.ts` tables) for each
Element in `SurfaceTree::Elements::Fn()`. The list was empty:
`SurfaceTree::Elements::Fn()` returned an empty slice, so Emit wrote no shared
TypeScript surface tree and `Emit/Source/Surface/Wind.rs` was an explicit
delegate for callers and contract tests. [Wind][Wind] 🍃 reads its route
manifest from `<Wind>/Source/Configuration/{Route,RouteCatalog}.ts`;
[Sky][Sky] 🌌 resolves [Wind][Wind] 🍃's route catalog through
`@codeeditorland/wind`.

### Emit-state cleanup

The typed `WaterEmitState` rows and their stale-file cleanup were retired with
Water generation when the pipeline was deleted; Maintain owns generation. The
historical emit file count covered generated-tree files, the override
`Surfaces.rs` mirror, authored override copies and sibling Element trees;
override `Module.rs`, `Matrix.rs` and `README.md` index/docs writes were not
counted.

### Pre-write validation

Historically, before writing, Emit refused a missing map (`Map_Missing`), a
missing or empty dictionary (`Dictionary_Missing`), a map or override row whose
candidate/surface is not in the dictionary
(`Emit refused: Non_Schema_Surface:<name>`), a malformed authored `Overrides.rs`
(`Override_Invalid:<reason>`), a malformed `Protocol.json`
(`Protocol_Invalid:<reason>`), and any non-product row from the RouteState
ledger. `Emit --Check` emitted into a temporary tree and compared the declared
`<Mountain>/Configuration/Generated/Surface` tree and, when a [Water][Water] 💧
overlay existed, the `<Mountain>/Configuration/Override/Surface` tree with the
committed trees (R22 gate); an absent committed tree was not a difference.

---

## Ownership Boundaries 🚧

- [**Water**][Water] 💧 is a research archive excluded from the Cargo workspace
  after the 2026-12-29 retirement. Historically it owned the route partition and
  parity ledgers at `Target/Coverage.json`, `Target/Policy.json`,
  `Target/Unobservable.json`, `Target/RouteState.json`, `Target/Replay.json`,
  `Target/Parity.json` and the `Research/Keys` crate; `Target/` and
  `Research/Keys/` are deleted. It read parsed ledgers and observations and
  never wrote [Mountain][Mountain] ⛰️ `Source/**` or a local classification. It
  historically wrote generated trees under
  `<Mountain>/Configuration/Generated/Surface/`,
  `<Mountain>/Configuration/Override/Surface/`,
  `<Vine>/Configuration/Generated/` and `<Cocoon>/Configuration/Generated/`;
  Maintain Codegen Surface, Protocol, LanguageFeatureSurface and
  MainThreadProtocol own those trees today.
- [**Mountain**][Mountain] ⛰️ owns its source, policy, state and health monitor.
  It compiles the Maintain-owned generated and override trees behind
  `Surface_Generated` and `Surface_Override`; runtime lookup prefers the
  override table.
- [**Rest**][Rest] ⛱️ owns the compiled `VS Code` tree and the schema parser
  (`Rest::Schema`); [Water][Water] 💧's `Schema` research crate reached the
  parser through a re-export facade and read [Rest][Rest] ⛱️'s declared fact
  tables under `<Rest>/Generated/Fact/` when present. [Water][Water] 💧 never
  compiled or owned the `VS Code` tree.
- [**Cocoon**][Cocoon] 🦋 hosts the vanilla extension host and compiles the
  Maintain-owned `Source/Protocol/Generated/MainThreadProtocol.ts` table;
  [**Vine**][Vine] 🌿 compiles the Maintain Codegen Protocol-owned RPC/proto
  rows. The [Vine][Vine] 🌿 gRPC contract is loopback-only, token-authenticated
  and optionally TLS-wrapped.
- [**Wind**][Wind] 🍃 owns its route manifest at
  `<Wind>/Source/Configuration/{Route,RouteCatalog}.ts`; [**Sky**][Sky] 🌌
  consumes it through `@codeeditorland/wind`. Historically [Water][Water] 💧
  emitted no shared TypeScript surface tree because
  `SurfaceTree::Elements::Fn()` returned an empty list.
- [**Common**][Common] 🧑🏻‍🏭 supplied `ProviderType::Enum` and shared schema types
  for the retired FeatureSurface map. [**SideCar**][SideCar] 🚃 receives the
  patched Node binary from `Node`. [**Maintain**][Maintain] 💪🏻 owns the build,
  update and format CLI.
- **Telemetry** is OTLP-only and dev-opt-in; span timestamps are Unix-epoch
  nanoseconds. [Water][Water] 💧 emits no telemetry spans; its probe events were
  local ledger data. **Builds** are single-Variant through
  `Maintain Build --Variant <name>`; the surviving [Water][Water] 💧 research
  crates are excluded from the workspace and are not built by it. `Target/` is
  build output and is gitignored; the historical ledgers were written by the
  matching [`Water`][Water] 💧 command rather than by hand.

---

## Gates 🚦

The route and ledger gates below are the historical Water research gates. The
`Emit` gates are retired with the deleted Emit crate; Maintain's own gates own
the current generated trees.

| Gate                      | Owner                                                                        | Refusal / condition                                                                                                        |
| ------------------------- | ---------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------- |
| Route gate                | `Coverage::Coverage::Gate::Check::Fn` / `Water Route`                        | `route/gap > 0`, `route/policyMissing > 0` or `unmatched > 0`                                                              |
| RouteState check          | `Flow::RouteState::Check::Fn`                                                | Row/state/count inconsistency, corroboration evidence/count mismatch, product boundary violation                           |
| Product boundary          | `Emit::Gate::Require::Fn` (retired)                                          | Missing/invalid ledger (`RouteState_Missing` / `RouteState_Invalid:<reason>`), non-product surface (`Non_Product_Surface`) |
| Emit schema validation    | `Emit::Emit::Fn` (retired)                                                   | `Map_Missing`, `Dictionary_Missing`, `Non_Schema_Surface`, `Override_Invalid`, `Protocol_Invalid`                          |
| Emit determinism          | Historical `Water Emit --Check` (R22; retired)                               | Temporary emitted tree differs from the committed generated/override trees                                                 |
| Naming gate               | `Surface::Surface::Gate::Fn` (retired) / `Core::Surface::Name::Gate_All::Fn` | Emitted identifier or map row absent from the schema/dictionary, or not a valid Rust identifier                            |
| Schema fixture round-trip | `Selfcheck` `fixture_round_trip` / `fixture_determinism`                     | Regenerated fixtures differ from the stored model, or two renders differ                                                   |
| Policy gate               | `Selfcheck` `policy`                                                         | `Policy.json` absent                                                                                                       |
| Receipts gate             | `Selfcheck` `receipts`                                                       | `Target/receipts/` absent or empty                                                                                         |
| Selfcheck sweep           | `Flow::Selfcheck::Fn::Fn`                                                    | Any of the thirteen gates reports `ok: false`; CLI exit 1                                                                  |

A failing gate is data (`ok: false` with a detail), not a process panic. The
selfcheck sweep records every gate and reports the aggregate `ok`.

---

## Related Documentation 📖

- [README.md](./README.md) - historical shape, source map, boundaries and
  commands
- [DeepDive.md](./DeepDive.md) - module-by-module contracts, data shapes, limits
  and gates
- [README.md](../../README.md) - [Water][Water] 💧 Element overview, integration
  and historical CLI reference
- `Emit/README.md` (retired) - the historical emitted contract, row table,
  override overlay and per-Element tree contract; the Emit crate is deleted
- [Harness/README.md](../../Harness/README.md) - live server pipeline and
  cleanup guarantee
- [Node/README.md](../../Node/README.md) - Node patch, build and provision story
- [Land Documentation](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/README.md)
- [Mountain Architecture](https://github.com/CodeEditorLand/Mountain/tree/Current/Documentation/GitHub/Architecture.md)
- [Cocoon Architecture](https://github.com/CodeEditorLand/Cocoon/tree/Current/Documentation/GitHub/Architecture.md)
- [Vine Architecture](https://github.com/CodeEditorLand/Vine/tree/Current/Documentation/GitHub/Architecture.md)
- [Wind Architecture](https://github.com/CodeEditorLand/Wind/tree/Current/Documentation/GitHub/Architecture.md)
- [Rest Architecture](https://github.com/CodeEditorLand/Rest/tree/Current/Documentation/GitHub/Architecture.md)
- [Sky Architecture](https://github.com/CodeEditorLand/Sky/tree/Current/Documentation/GitHub/Architecture.md)

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Water) |
[Report an Issue](https://github.com/CodeEditorLand/Water/issues)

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
