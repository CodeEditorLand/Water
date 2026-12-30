# [Water][Water] 💧 - Splash Repository and Probe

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

[**Water**][Water] 💧 was the Splash repository and probe for the
[**Land**][Land] 🏞️ Code Editor: a `VS Code` parity ledger and generator. It
historically owned the parity ledgers and the `Keys` research crate, read parsed
ledgers and observations, and never wrote [Mountain][Mountain] ⛰️'s source tree
or a local classification. The surviving tree is a research archive excluded
from the Cargo workspace; generation and the `Keys` crate are retired.

Refer to [Architecture.md](./Architecture.md) for the model, the
forward/reverse/reconcile pipelines, the generated trees and the ownership
boundaries. Refer to [DeepDive.md](./DeepDive.md) for the module-by-module
contracts, data shapes, limits and gates.

Paths in this set are relative to the [Water][Water] 💧 Element root unless they
name a sibling Element. `<Mountain>`, `<Vine>`, `<Cocoon>`, `<Wind>`, `<Rest>`
and `<Common>` are placeholders for those Element roots.

> [!IMPORTANT]
>
> Historically [Water][Water] 💧 never wrote [Mountain][Mountain] ⛰️ `Source/**`
> or a local classification. It wrote generated trees under
> `<Mountain>/Configuration/Generated/Surface/`,
> `<Mountain>/Configuration/Override/Surface/`,
> `<Vine>/Configuration/Generated/` and `<Cocoon>/Configuration/Generated/`; the
> Water-owned ledgers lived under `Target/`. Water generation is retired:
> Maintain Codegen Surface, Protocol, LanguageFeatureSurface and
> MainThreadProtocol own the trees today, and `Target/` is deleted.

---

## Table of Contents 📑

1. [Current shape](#current-shape)
2. [Source map](#source-map)
3. [Boundaries](#boundaries)
4. [Commands](#commands)
5. [Documentation](#documentation)

---

## Current shape 🧱

- **Role and ownership.** [Water][Water] 💧 is a research archive excluded from
  the Cargo workspace after the 2026-12-29 retirement. Historically it owned
  `Target/Coverage.json`, `Target/Policy.json`, `Target/Unobservable.json`,
  `Target/RouteState.json`, `Target/Replay.json`, `Target/Parity.json` and the
  `Research/Keys` crate; `Target/` and `Research/Keys/` are deleted. It read
  parsed ledgers and observations; it never wrote [Mountain][Mountain] ⛰️
  `Source/**` or a local classification.
- **Forward, reverse, reconcile.** Forward (retired) parsed the `VS Code`
  schema, mapped schema surfaces to tiles and emitted [Mountain][Mountain] ⛰️'s
  generated tree; Maintain Codegen Surface/Protocol/LanguageFeatureSurface now
  own that generation. Reverse attaches the probe addon to a live `VS Code`
  server, records surface calls, drains events, normalizes them against the
  schema and classifies replay parity. Reconcile computed the declared / emitted
  / observed / gap ledger and ran the whole pipeline to a digest-stable
  fixpoint.
- **Model chain.**
  `Fabric → Weave → Strand → Seep → Tile → Layer → Water → Splash`. The core
  model is the `Fabric`: `Port` rows (`Surface`, `Boundary`, `Host` or
  `Capability`) joined by directed `Wire` rows and selected into a legal
  `Weave`. A `Wafer` is the working row; a `Tile` is the durable row written to
  the repository (`Target/Water.redb` plus `Target/Tile/<Route>/<slug>.json`); a
  `Seep` validates one crossing of a wire; a `Layer` wraps a tile in an onion
  chain; [`Water`][Water] 💧 is the repository; `Splash` is the process that
  diffs the gap, promotes tiles and runs one full loop pass.
- **Shared readers and identity.** In the surviving research `Core` crate,
  `Core::Input` owns the shared readers (`Schema`, `Dictionary`, `Events`,
  `Rows`) and `Core::Surface` owns exact surface identity. Historically
  `Core::Surface::Artifact::Table::Fn` wrote the shared Rust/TypeScript/JSON
  identity table at `Target/SurfaceTable.{json,rs,ts}`; `Target/` is deleted.
- **Generated outputs.** Maintain Codegen
  Surface/Protocol/LanguageFeatureSurface own [Mountain][Mountain] ⛰️'s
  `<Mountain>/Configuration/Generated/Surface/` tree (`Surfaces.rs` with the
  `NATIVE` handler table, `Contract.rs`, slim `Module.rs`, `RPC.rs`,
  `ILanguageFeaturesService.rs`) and the
  `<Mountain>/Configuration/Override/Surface/Surfaces.rs` mirror; Water's legacy
  Emit outputs (`Matrix.rs`, `Route.rs`, per-surface modules, override
  `Module.rs`/`Matrix.rs`) are retired. Maintain Codegen Protocol also emits
  [Vine][Vine] 🌿's `<Vine>/Configuration/Generated/` tree (`RPC.rs`,
  `Module.rs`, `Protocol.proto`). It no longer writes a [Cocoon][Cocoon] 🦋
  generated tree: Maintain Codegen MainThreadProtocol owns
  `Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts`.
- **[Wind][Wind] 🍃 and [Sky][Sky] 🌌.** [Wind][Wind] 🍃 reads its route
  manifest from `<Wind>/Source/Configuration/{Route,RouteCatalog}.ts`;
  [Sky][Sky] 🌌 resolves [Wind][Wind] 🍃's route catalog through
  `@codeeditorland/wind`. Historically `SurfaceTree::Elements::Fn()` returned an
  empty list, so Water Emit wrote no shared TypeScript surface tree;
  `Emit/Source/Surface/SurfaceTree/Write_Element.rs` was the explicit generator
  for callers and contract tests. The Emit crate is deleted.
- **Language and crates.** [Water][Water] 💧 is a Rust Element research archive:
  `Cargo.toml` declares the [`Water`][Water] 💧 binary at
  `Configuration/Source/Binary.rs` and the `LibraryWater` library at
  `Configuration/Source/Library.rs`; there is no pnpm package manifest at the
  Element root. Historically its TypeScript assets (`Addon/Probe.ts`,
  `Script/**`, `Extension/Extension.ts`) were compiled by [Rest][Rest] ⛱️
  through `Compile::Probe!` and listed in `tsconfig.json`; that proc macro moved
  to `Element/Maintain/Compile` as `Compile::Template!` and the surviving source
  keeps its historical `Compile::Probe!` references. The archive carries 20
  Cargo manifests (the root crate plus 19 research crates); the standalone
  `Research/Keys` crate is deleted, and `Element/Water` is excluded from the
  root Cargo workspace.
- **Source and generated counts.** `Configuration/Source` holds 16 module
  directories and 35 top-level `.rs` files (99 `.rs` files total). The
  checked-in Maintain-owned generated trees carry: [Mountain][Mountain] ⛰️ 5
  `.rs` files (`Contract.rs`, `Surfaces.rs`, `RPC.rs`, `Module.rs`,
  `ILanguageFeaturesService.rs`), 403 surface rows (28 `Native` / 375
  `Passthrough`), 28 `NATIVE` handlers, and `RPC.rs` tables of 172 handlers /
  1037 methods / 565 dispatch rows / 3 gap rows; Override 1 file (`Surfaces.rs`)
  with 195 rows (108 `Discard` / 46 `Native` / 41 `Relay`); [Vine][Vine] 🌿 3
  generated files (`RPC.rs`, `Module.rs`, `Protocol.proto`) with 172 handler
  rows and 172 proto RPCs; [Cocoon][Cocoon] 🦋 1 generated file
  (`MainThreadProtocol.ts`, 89 shapes / 565 methods, 565 `Relay`, 0 `Upstream`).
  Historically, Water Emit's frozen baseline was [Mountain][Mountain] ⛰️ 410
  files / 409 `.rs` / 1 `.json`, 402 surface rows (28 `Native` / 374
  `Passthrough`), 402 per-surface tile modules, `Matrix.rs` and `Route.rs`;
  Override 4 files including `Module.rs` and `Matrix.rs`. Regenerate with
  Maintain Codegen Surface/Protocol/LanguageFeatureSurface and Maintain Codegen
  MainThreadProtocol; never hand-edit the trees.
- **Land context.** Land has 17 Elements: [Air][Air] 🪁, [Cache][Cache] 📦,
  [Cocoon][Cocoon] 🦋, [Common][Common] 🧑🏻‍🏭, [Echo][Echo] 📣,
  [Exchange][Exchange] 🔁, [Grove][Grove] 🌳, [Maintain][Maintain] 💪🏻,
  [Mist][Mist] 🌫️, [Mountain][Mountain] ⛰️, [Rest][Rest] ⛱️,
  [SideCar][SideCar] 🚃, [Sky][Sky] 🌌, [Vine][Vine] 🌿, [Water][Water] 💧,
  [Wind][Wind] 🍃, [Worker][Worker] 🍩. [Rest][Rest] ⛱️ owns the compiled
  `VS Code` tree; there is no Output Element. Telemetry is OTLP-only and
  dev-opt-in; span timestamps are Unix-epoch nanoseconds. Builds are
  single-Variant through `Maintain Build --Variant <name>`. The [Vine][Vine] 🌿
  gRPC contract is loopback, token-authenticated and optionally TLS-wrapped.

---

## Source map 🗺️

Historically, [Water][Water] 💧 was a Rust workspace with the root crate under
`Configuration/Source/` and generator/probe crates beside it; the surviving tree
is a research archive excluded from the Cargo workspace.

| Path                                     | Role                                                                                                                                                                                              |
| ---------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Configuration/Source/Library.rs`        | Library root: declares the `Model`, `Unit`, `Measure`, `Runtime` and `Interface` routers, re-exports every module at the crate root, and historically re-exported the generator and probe crates. |
| `Configuration/Source/Binary.rs`         | [`Water`][Water] 💧 binary entry; parses and dispatches the CLI.                                                                                                                                   |
| `Configuration/Source/CLI/`              | Parser tree and dispatch: `Root`, `Verb`, `Run`, `Version`, and `Run/{Collect,Compare_Tree,Drain,Emit_Check,VSCode}`.                                                                             |
| `Configuration/Source/Export/` (deleted) | Retired custom export dialect (`DIALECT.rs`) and payload contracts (`EXPORTS.rs`); deleted with the `Export` module.                                                                              |
| `Configuration/Source/Fabric/`           | `Legal`, `Enumerate`, `Strand` and `Find` over ports, wires and weaves.                                                                                                                           |
| `Configuration/Source/Layer/`            | `Chain::Fn` orders layers and `Chain::Trace` renders the onion trace.                                                                                                                             |
| `Configuration/Source/LayerKind/`        | `Str` label for the six middleware kinds.                                                                                                                                                         |
| `Configuration/Source/Node/`             | `Apply` and `Reset` for the Node patch through `git2`.                                                                                                                                            |
| `Configuration/Source/Profile/`          | `Fold` aggregates events into profile rows.                                                                                                                                                       |
| `Configuration/Source/Promoter/`         | `Rule`, `Load` (`Base`, `Defaults`, `Fn`) and `Classify` for rules-as-data promotion.                                                                                                             |
| `Configuration/Source/Repository/`       | `Handle`, `Database`, `Table`, `Path`, `Read`, `Write`, `Merge` and the `Target/Water.redb` tables.                                                                                               |
| `Configuration/Source/Role/`             | `Str` label for the four port roles.                                                                                                                                                              |
| `Configuration/Source/Seep/`             | `Check` validates one wire crossing against the hop matrix.                                                                                                                                       |
| `Configuration/Source/Splash/`           | `Diff` (gap), `Promote` (tile to `Active` with a receipt) and `Run` (one full loop pass).                                                                                                         |
| `Configuration/Source/State/`            | `Str` and `From` for the sixteen tile states.                                                                                                                                                     |
| `Configuration/Source/Tile/`             | `From` converts a `Wafer` into a durable `Tile`.                                                                                                                                                  |
| `Configuration/Source/VSCode/`           | `Parse` ([Rest][Rest] ⛱️ fact tables or OXC fallback) and `Report` for the `VS Code` repository.                                                                                                  |
| `Configuration/Source/Wafer/`            | `New`, `Clone` and `Transition` for the working row and its state machine.                                                                                                                        |
| `Core/`                                  | Light generation core: `Home`, `Input` shared readers, `Join`, `Surface` identity and `Core::Surface::Artifact::Table::Fn`.                                                                       |
| `Map/`                                   | Exact schema surface name map (`Target/Map/Mountain.json` in the [Water][Water] 💧 output directory; historical output).                                                                           |
| `Emit/`                                  | Retired and deleted: historically the Mountain/Vine/Cocoon generated trees, the Override/Surface overlay, manifests and the pre-write product gate.                                               |
| `Coverage/`                              | Declared/emitted/observed/gap ledger, route partition and the hard route gate.                                                                                                                    |
| `Reverse/`                               | Observed-to-schema normalization, `Reverse.json` and historical Mountain-side stubs.                                                                                                              |
| `Parity/`                                | Parity classification, `Replay`, `Shortcuts`, `Differential`, `Oracle`, `UI` and `CrossProcess`.                                                                                                  |
| `Policy/`                                | Deterministic AST call-fact classification and test-span corroboration.                                                                                                                           |
| `Flow/`                                  | Fixpoint flow, `RouteState`, `Corroboration`, `Promotion`, `RouteRecord`, `Selfcheck`, `Docs` and `Revision`.                                                                                     |
| `Schema/`                                | Re-export facade over [Rest][Rest] ⛱️'s `Rest::Schema` parser.                                                                                                                                    |
| `Harness/`                               | End-to-end live `VS Code` server orchestration.                                                                                                                                                   |
| `Shock/`                                 | Inspector/CDP probe from the outside: resolve, connect, attach, call, drain, switch.                                                                                                              |
| `Events/`                                | Probe memory: record, ring store, durable journal, live socket and parameters.                                                                                                                    |
| `Addon/`                                 | napi-rs `probe.node` shell over `Events`, plus `Probe.ts`.                                                                                                                                        |
| `Compile/`                               | Moved to `Element/Maintain/Compile`; deleted from Water.                                                                                                                                          |
| `Script/`                                | Injected scripts (`Attach`, `Call`, `Drain`, `Switch`) as `.ts` files historically compiled by [Rest][Rest] ⛱️.                                                                                   |
| `Extension/`                             | Procedural `water-probe` extension, strategy maps, typed argument samples and synthetic providers.                                                                                                |
| `Environment/`                           | Ephemeral, role-scoped pnpm environments.                                                                                                                                                         |
| `Typecheck/`                             | In-process `tsrs` type checking with structured diagnostics.                                                                                                                                      |
| `Node/`                                  | Node patch apply/build/provision crate; `Node/Patch/` holds the unified patches.                                                                                                                  |
| `Example/`                               | `Record` and `Passthrough` example crates for the miniature demo.                                                                                                                                 |
| `Override/Surface/`                      | Retired and deleted: historically authored override rows (`Overrides.rs`), the override README and authored override tile files.                                                                  |
| `Research/Keys/`                         | Retired and deleted: historically the standalone research-only `ResearchKeys` crate (typed `Keys.rs` fixture).                                                                                    |
| `Test/`                                  | Crate test targets, including `Test/Assembly.rs`.                                                                                                                                                 |
| `Documentation/`                         | Rust API documentation under `Documentation/Rust/` and this GitHub documentation set.                                                                                                             |

---

## Boundaries 🚧

- **Owned ledgers.** Historically, [Water][Water] 💧 owned the route partition
  and parity ledgers at `Target/Coverage.json`, `Target/Policy.json`,
  `Target/Unobservable.json`, `Target/RouteState.json`, `Target/Replay.json` and
  `Target/Parity.json`, plus the typed `Research/Keys/Keys.rs` fixture.
  `Target/` and `Research/Keys/` are deleted with the 2026-12-29 retirement. It
  read parsed ledgers and observations; it never wrote [Mountain][Mountain] ⛰️
  `Source/**` or a local classification.
- **Generated trees only (historical).** Historically, [Water][Water] 💧 wrote
  `<Mountain>/Configuration/Generated/Surface/`,
  `<Mountain>/Configuration/Override/Surface/`,
  `<Vine>/Configuration/Generated/` and `<Cocoon>/Configuration/Generated/`.
  Maintain Codegen Surface, Protocol, LanguageFeatureSurface and
  MainThreadProtocol now own those trees. [Mountain][Mountain] ⛰️ owns its
  source, policy, state and health monitor; [Mountain][Mountain] ⛰️ compiles the
  generated tree behind `Surface_Generated` and the override tree behind
  `Surface_Override`; [Vine][Vine] 🌿 and [Cocoon][Cocoon] 🦋 compile the
  Maintain-owned generated trees behind `Surface_Generated`. Runtime lookup
  prefers the override table.
- **[Rest][Rest] ⛱️ owns the compiled VS Code tree.** [Water][Water] 💧's
  `Schema` research crate reached the schema parser through the re-export facade
  (`Rest::Schema`) and read [Rest][Rest] ⛱️'s declared fact tables under
  `<Rest>/Generated/Fact/` when present. [Water][Water] 💧 never compiled or
  owned the `VS Code` tree.
- **[Wind][Wind] 🍃 and [Sky][Sky] 🌌.** [Wind][Wind] 🍃 owns its route manifest
  at `<Wind>/Source/Configuration/{Route,RouteCatalog}.ts`; [Sky][Sky] 🌌
  consumes it through `@codeeditorland/wind`. Historically [Water][Water] 💧
  emitted no shared TypeScript surface tree because
  `SurfaceTree::Elements::Fn()` returned an empty list.
- **[Cocoon][Cocoon] 🦋 and [Vine][Vine] 🌿.** [Cocoon][Cocoon] 🦋 and
  [Vine][Vine] 🌿 compile the Maintain-owned generated protocol and RPC rows.
  The [Vine][Vine] 🌿 gRPC contract is loopback-only, token-authenticated and
  optionally TLS-wrapped.
- **Telemetry.** Telemetry is OTLP-only and dev-opt-in. [Water][Water] 💧 emits
  no telemetry spans; its probe events were local ledger data.
- **Builds and outputs.** Builds are single-Variant through
  `Maintain Build --Variant <name>`; the surviving [Water][Water] 💧 research
  crates are excluded from the workspace and are not built by it. `Target/` is
  build output and is gitignored; the historical ledgers were written by the
  matching [`Water`][Water] 💧 command rather than by hand.

---

## Commands 📟

Historically, the binary ran from the [Water][Water] 💧 Element root with
`cargo run -p Water -- <Verb>`. Flags were spelled with their long names; the
parser owns the command surface (`Configuration/Source/CLI/Verb.rs`). The CLI
source survives in the research archive, which is excluded from the Cargo
workspace; the verbs below are historical reference.

| Verb           | Command                                                                                                     |
| -------------- | ----------------------------------------------------------------------------------------------------------- |
| `Demo`         | `cargo run -p Water -- Demo [--Dir <dir>]`                                                                  |
| `VSCode`       | `cargo run -p Water -- VSCode --Repo <Editor> --Dir <dir>`                                                  |
| `Shock`        | `cargo run -p Water -- Shock --Target <host:port,...> --Dir <dir>`                                          |
| `Switch`       | `cargo run -p Water -- Switch --Target <host:port,...> --Mode on\|off`                                      |
| `Drain`        | `cargo run -p Water -- Drain --Target <host:port,...> --Dir <dir>`                                          |
| `Map`          | `cargo run -p Water -- Map --WaterDir <dir>`                                                                |
| `Dictionary`   | `cargo run -p Water -- Dictionary --WaterDir <dir>`                                                         |
| `SurfaceTable` | `cargo run -p Water -- SurfaceTable --WaterDir <dir>`                                                       |
| `Emit`         | `cargo run -p Water -- Emit --Mountain <MountainRoot> --WaterDir <dir> [--Check]`                           |
| `Environment`  | `cargo run -p Water -- Environment --Editor <Editor> --Out <dir> --Role development\|production\|extension` |
| `Typecheck`    | `cargo run -p Water -- Typecheck --Path <dir>`                                                              |
| `Schema`       | `cargo run -p Water -- Schema --Editor <Editor> --WaterDir <dir>`                                           |
| `Coverage`     | `cargo run -p Water -- Coverage --Editor <Editor> --WaterDir <dir>`                                         |
| `Route`        | `cargo run -p Water -- Route --WaterDir <dir> [--Promote]`                                                  |
| `Corroborate`  | `cargo run -p Water -- Corroborate --WaterDir <dir>`                                                        |
| `RouteState`   | `cargo run -p Water -- RouteState --WaterDir <dir>`                                                         |
| `Routes`       | `cargo run -p Water -- Routes --WaterDir <dir>`                                                             |
| `Reverse`      | `cargo run -p Water -- Reverse --WaterDir <dir>`                                                            |
| `Parity`       | `cargo run -p Water -- Parity --WaterDir <dir>`                                                             |
| `Flow`         | `cargo run -p Water -- Flow --Editor <Editor> --WaterDir <dir> [--MaxPasses <n>] [--Live]`                  |
| `Selfcheck`    | `cargo run -p Water -- Selfcheck --WaterDir <dir>`                                                          |
| `Docs`         | `cargo run -p Water -- Docs --WaterDir <dir> --DocsDir <docs-dir>`                                          |
| `Node`         | `cargo run -p Water -- Node --Repo <Repo> --Patch <Patch> [--Reset]`                                        |
| `Harness`      | `cargo run -p Water -- Harness --Editor <Editor> --WaterDir <dir> --Port <port>`                            |
| `NodeBuild`    | `cargo run -p Water -- NodeBuild --Repo <Repo> --Patch <Patch> --Prefix <Prefix>`                           |
| `Policy`       | `cargo run -p Water -- Policy --Editor <Editor> --Out <dir>`                                                |
| `Oracle`       | `cargo run -p Water -- Oracle --Editor <Editor> --WaterDir <dir>`                                           |

`Flow --MaxPasses` defaults to 8. Historically, `Emit --Check` emitted into a
temporary tree and compared it with the committed generated trees (the R22
gate); the Emit crate is deleted.

> [!NOTE] **Research archive.** `Element/Water` is excluded from the root Cargo
> workspace after the 2026-12-29 retirement. The build, test and demo commands
> below are retained as the historical research reference; they are not part of
> the Land build.

Build and test from the [Water][Water] 💧 Element root (historical):

```sh
cargo build -p Water
cargo build -p Addon   # builds probe.node
cargo test -p Water
```

The miniature demo is the shortest end-to-end check (historical):

```sh
cargo run -p Water -- Demo
```

---

## Documentation 📖

| Document                                                                                                              | Description                                                                                                         |
| --------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| [Architecture.md](./Architecture.md)                                                                                  | Model, forward/reverse/reconcile pipelines, generated trees and ownership gates                                     |
| [DeepDive.md](./DeepDive.md)                                                                                          | Module-by-module contracts, data shapes, state machines, limits and gates                                           |
| [README.md](../../README.md)                                                                                          | [Water][Water] 💧 Element overview, integration, historical CLI reference and related documentation                  |
| [CHANGELOG.md](../../CHANGELOG.md)                                                                                    | Version history                                                                                                     |
| `Emit/README.md` (retired)                                                                                            | Historical generated contract, row table, override overlay and per-Element tree contract; the Emit crate is deleted |
| [Harness/README.md](../../Harness/README.md)                                                                          | Live server pipeline, stages, outputs and cleanup guarantee                                                         |
| [Node/README.md](../../Node/README.md)                                                                                | Node patch, build and provision story                                                                               |
| [Land Documentation](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/README.md)              | Land documentation index                                                                                            |
| [Mountain Architecture](https://github.com/CodeEditorLand/Mountain/tree/Current/Documentation/GitHub/Architecture.md) | Consumer of the Maintain-owned generated and override trees                                                         |
| [Cocoon Architecture](https://github.com/CodeEditorLand/Cocoon/tree/Current/Documentation/GitHub/Architecture.md)     | Consumer of the Maintain-owned `MainThreadProtocol.ts` table                                                        |
| [Vine Architecture](https://github.com/CodeEditorLand/Vine/tree/Current/Documentation/GitHub/Architecture.md)         | Consumer of the Maintain-owned generated RPC/proto tree                                                             |
| [Wind Architecture](https://github.com/CodeEditorLand/Wind/tree/Current/Documentation/GitHub/Architecture.md)         | Route manifest owner consumed by [Sky][Sky] 🌌                                                                       |
| [Rest Architecture](https://github.com/CodeEditorLand/Rest/tree/Current/Documentation/GitHub/Architecture.md)         | Compiled `VS Code` tree and schema parser owner                                                                     |
| [Sky Architecture](https://github.com/CodeEditorLand/Sky/tree/Current/Documentation/GitHub/Architecture.md)           | Consumer of `@codeeditorland/wind`                                                                                  |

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
