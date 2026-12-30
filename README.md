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

# [**Water**][Water] 💧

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
> [Research.md](./Research.md).

[**Water**][Water] 💧 was the Splash repository and probe for the
[**Land**][Land] 🏞️ Code Editor: a `VS Code` parity ledger and generator. It
historically owned the parity ledgers and the `Keys` research crate, read parsed
ledgers and observations, and never wrote [Mountain][Mountain] ⛰️'s source tree
or a local classification. The surviving tree is a research archive excluded
from the Cargo workspace; generation and the `Keys` crate are retired.

[![License: CC0-1.0](https://img.shields.io/badge/License-CC0_1.0-lightgrey.svg)](https://github.com/CodeEditorLand/Water/tree/Current/LICENSE)
[<img src="https://editor.land/Image/Rust.svg" width="14" alt="Rust" />](https://www.rust-lang.org/)
[![Crates.io](https://img.shields.io/crates/v/Water.svg)](https://crates.io/crates/Water)
[<img src="https://editor.land/Image/Rust.svg" width="14" alt="Rust" />](https://www.rust-lang.org/)
[![Rust Version](https://img.shields.io/badge/Rust-1.85.0+-orange.svg)](https://www.rust-lang.org/)
[![Edition](https://img.shields.io/badge/Edition-2024-blue.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)

**[Rust API Documentation](https://rust.documentation.water.editor.land/)** 📖

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Key Features](#key-features)
3. [Historical Shape](#historical-shape)
4. [Research Keys (retired)](#research-keys-retired)
5. [Boundaries](#boundaries)
6. [Core Architecture Principles](#core-architecture-principles)
7. [System Architecture](#system-architecture)
8. [Key Components](#key-components)
9. [Crates](#crates)
10. [How the Probe Works](#how-the-probe-works)
11. [Project Structure](#project-structure)
12. [In the Land Project](#in-the-land-project)
13. [Getting Started](#getting-started)
14. [Compatibility](#compatibility)
15. [API Reference](#api-reference)
16. [Related Documentation](#related-documentation)
17. [License](#license)
18. [Changelog](#changelog)
19. [Funding & Acknowledgements](#funding--acknowledgements)

---

## Overview 📋

> **The `VS Code` workbench declares thousands of API surfaces across
> `vscode.d.ts`, `extHost.protocol.ts` and the provider registries, while
> [`Mountain`][Mountain] ⛰️ implements a hand-written subset. Nothing keeps a
> single ledger of what is declared, what was generated, what was actually
> observed at runtime, and what is still missing - so parity is guessed, not
> proven.**

_"Every surface is named by `VS Code`, emitted by generation, observed in a live
run, and reconciled against the gap - until the flow digest stops moving."_

**Role and ownership (historical).** Water/Route plane, owner
[`Water`][Water] 💧: [Water][Water] 💧 was the Splash repository and probe for
Land. Historically it owned `Target/Coverage.json`, `Target/Policy.json`,
`Target/Unobservable.json`, `Target/RouteState.json`, `Target/Replay.json`,
`Target/Parity.json` and the `Research/Keys` crate; `Target/` and
`Research/Keys/` are deleted with the 2026-12-29 retirement. It read parsed
ledgers and observations; it never wrote [Mountain][Mountain] ⛰️ `Source/**` or
a local classification. The surviving tree is a research archive excluded from
the Cargo workspace.

[**Water**][Water] 💧's surviving research crates model the editor's
communication fabric as a technology-agnostic graph, keep every unit of work as
a durable file-backed row, and historically drove a two-way loop between the
`VS Code` declaration and the running editor:

- **Forward** (retired) - parsed the `VS Code` schema, derived the
  FeatureSurface map, mapped the schema surfaces to tiles, and emitted
  [Mountain][Mountain] ⛰️'s `Element/Mountain/Configuration/Generated/Surface/`
  tree. Maintain Codegen Surface/Protocol/LanguageFeatureSurface now own that
  generation.
- **Reverse** - attach a probe addon to a live `VS Code` server, record every
  surface call in Rust memory, drain the events, normalize them against the
  schema, and classify replay parity.
- **Reconcile** - compute the declared / emitted / observed / gap ledger and run
  the whole pipeline to a digest-stable fixpoint.

Historically, [Water][Water] 💧 is what turned `VS Code` compatibility from a
guess into a ledger. It recorded every API surface the workbench declares, what
was generated, and what was observed in a live run. The remaining gap was
explicit, so the editor's `VS Code` parity could be checked instead of assumed.
Generation is retired (2026-12-29); the surviving crates are a research archive
excluded from the Cargo workspace.

The architecture chain is
`Fabric → Weave → Strand → Seep → Tile → Layer → Water → Splash`. The core model
is the `Fabric`: `Port` rows (a `Surface`, `Boundary`, `Host` or `Capability`)
joined by directed `Wire` rows and selected into a legal `Weave`. A `Wafer` is
the working row while developing; a `Tile` is the durable row written to the
repository (`Target/Water.redb` plus `Target/Tile/<Route>/<slug>.json`;
`Target/` is deleted). A `Seep` validates one crossing of a wire, a `Layer`
wraps a tile in an onion chain, [`Water`][Water] 💧 is the repository, and
`Splash` is the process that diffs the gap, promotes tiles and runs one full
loop pass. `Core::Input` owns the shared readers (`Schema`, `Dictionary`,
`Events`, `Rows`), `Core::Surface` owns exact surface identity, and
`Core::Surface::Artifact::Table::Fn` historically wrote the shared
Rust/TypeScript/JSON identity table (`Target/SurfaceTable.*`; `Target/` is
deleted). Historically, [Water][Water] 💧 owned the `FeatureSurface` map and
emitted [Mountain][Mountain] ⛰️'s
`Element/Mountain/Configuration/Generated/Surface/` tree; Maintain Codegen
LanguageFeatureSurface now owns the FeatureSurface map, and the `Surface`/`Emit`
crates are deleted. `SurfaceTree::Elements::Fn()` was empty, so Water Emit wrote
no shared TypeScript surface tree. [Wind][Wind] 🍃 reads its route manifest at
`Element/Wind/Source/Configuration/Route.ts` and
`Element/Wind/Source/Configuration/RouteCatalog.ts`, and [Sky][Sky] 🌌 resolves
[Wind][Wind] 🍃's route catalog through its `@codeeditorland/wind` dependency.

**[Water][Water] 💧 was engineered to:**

1. **Model the Fabric** - Declare ports, wires, weaves, seeps and layers so
   transport legality and technology selection are checked by rules, not by
   convention (`Fabric`, `Seep`, `Layer`). The model crates survive in the
   research archive.
2. **Generate the Trees (retired)** - Historically, turn the `VS Code` schema
   and the [Mountain][Mountain] ⛰️ name map into
   `Element/Mountain/Configuration/Generated/Surface/` (`Surfaces.rs` with the
   `NATIVE` handler table, `Contract.rs`, `Module.rs`, `Matrix.rs`, `RPC.rs` and
   `Route.rs`), the `Element/Mountain/Configuration/Override/Surface/` mirror of
   the authored `Override/Surface/` overlay, and the
   `Element/Vine/Configuration/Generated/` and
   `Element/Cocoon/Configuration/Generated/` trees. Water Emit and its legacy
   outputs (`Matrix.rs`, `Route.rs`, per-surface modules, override
   `Module.rs`/`Matrix.rs`) are retired; Maintain Codegen
   Surface/Protocol/LanguageFeatureSurface own generation today.
3. **Probe a Live Server** - Load a napi-rs addon into a running `VS Code`
   server, wrap `vscode`, Node builtins, `RPCProtocol` and `child_process`, and
   keep the events in Rust memory (`Addon`, `Events`, `Shock`).
4. **Reconcile the Ledger** - Compute `Target/Coverage.json`,
   `Target/Reverse.json` and `Target/Parity.json` from the schema, the map and
   the observed events (`Coverage`, `Reverse`, `Parity`, `Policy`). These were
   historical `Target/` outputs; the research crates retain the reconciliation
   contracts and `Target/` is deleted.
5. **Close the Loop (historical)** - Run schema →
   `Core::Surface::Artifact::Table::Fn` → surface → map → emit (retired) →
   coverage → reverse → parity (plus an optional live harness pass) until the
   digest repeats (`Flow`, `Selfcheck`), recording file-backed revisions
   (`Flow::Flow::Revision`) and generating `Target/Docs/GOALS.md`
   (`Flow::Flow::Docs`).

> [!NOTE] **Fidelity:** Historically, [Water][Water] 💧 was the generation
> pipeline (probes -> Tiles -> exported representations). Reading `VS Code`
> source and porting it by hand is equally faithful when it follows the same
> declaration; it is not less faithful than [Water][Water] 💧. The generation
> pipeline is now retired.

---

## Key Features 💧

- **Fabric Legality.**

    `Fabric::Legal` decides whether a transport may cross a wire.
    `Fabric::Enumerate` validates a technology selection into a legal weave.
    `Fabric::Strand` enumerates every legal path between two ports. Unknown
    technologies and illegal wires are refused, never guessed.

- **Durable Repository.**

    [Water][Water] 💧 is a repository: tiles, layers, events, profiles, receipts
    and decisions live as files whose path is their identity, with
    `Target/Water.redb` tables (`Tile`, `Receipt`) and
    `Target/Tile/<Route>/<slug>.json` projections. Canonical JSON is sealed by
    SHA-256. `Repository::Merge` owns the CRDT rule (none → write, same digest →
    no-op, different digest → `Digest_Conflict`).

- **Layer Chain.**

    Six layer kinds (`Middleware`, `Guard`, `Override`, `Retire`, `Rollback`,
    `Relay`) are ordered by precedence tens (10, 20, 30). `Layer::Chain` orders
    the chain and refuses precedence collisions. The chain runs as an onion
    around the provider.

- **Splash Loop.**

    `Splash::Diff` computes the gap (declared - observed - tested -
    implemented). `Splash::Promote` moves a tile to `Active` with a receipt.
    `Splash::Run` is one full pass: fold profiles, observe tiles, promote
    mechanical rows, validate layers, write the repository, report.

- **Name Map and FeatureSurface.**

    `Map` derives one exact row per `Dictionary.json` surface
    (`Target/Map/Mountain.json`, 403 exact rows; no fuzzy matching; historical
    output and `Target/` is deleted). The `FeatureSurface` map moved to Maintain
    Codegen LanguageFeatureSurface
    (`Element/Maintain/CodegenLanguageFeatureSurface/Source/LanguageFeatureSurface`);
    Water's `Surface` crate and CLI verb are removed. `Core::Surface` is the
    single identity owner (`Schema::Declared`, `Schema::Callable`,
    `Schema::Fields`, `Schema::API`, `Dictionary::Dictionary`,
    `Dictionary::Aliases`, `Union::Union`, `Name::Normalize`, `Name::Gate`,
    `Schema::Metadata`). Historically, `Core::Surface::Artifact::Table::Fn`
    wrote `Target/SurfaceTable.{json,rs,ts}` with identical rows for Rust and
    TypeScript; `Target/` is deleted. Artifact names come from the parsed schema
    interface, never hand-typed.

- **Generated Tree (historical).**

    Maintain Codegen Surface/Protocol/LanguageFeatureSurface now own
    [Mountain][Mountain] ⛰️'s
    `Element/Mountain/Configuration/Generated/Surface/` tree (`Surfaces.rs` with
    the `NATIVE` handler table, `Contract.rs`, slim `Module.rs`, `RPC.rs`,
    `ILanguageFeaturesService.rs`) and the `Override/Surface/Surfaces.rs`
    mirror. Water Emit is deleted and its legacy outputs (`Matrix.rs`,
    `Route.rs`, per-surface modules, override `Module.rs`/`Matrix.rs`, and the
    Water `Override/Surface/` authored tree) are retired. Historically, optional
    shared TypeScript outputs (`SurfaceTable.ts`/`Module.ts` and
    `Policy.ts`/`Shortcuts.ts`/`UI.ts`/`Protocol.ts` tables written by the
    explicit `Write_Element::Fn` generator) were rendered through the
    `Syntactic::TypeScript::Machine` (OXC parse of the authored skeleton, typed
    `Model::Value::Enum`, `oxc_codegen`, round-trip and tsrs gate), not by
    template text splicing. Cocoon's protocol table is owned by Maintain Codegen
    MainThreadProtocol (`Source/Protocol/Generated/MainThreadProtocol.ts`), not
    Water Emit. Historically, `Override/Surface/**` (authored under
    `Override/Surface/`) was overlaid on
    `Element/Mountain/Configuration/Override/Surface/` (`Overrides.rs` parsed
    with `syn`, validated against `Dictionary.json`; the source was resolved by
    `Emit::Emit::Override_Root::Fn` from `WaterDir` or its sibling when
    `WaterDir` was the `Target` directory). The authored table has 195 rows (108
    `Discard` / 46 `Native` / 41 `Relay`) and Maintain Codegen Surface emits it
    as the sorted `Element/Mountain/Configuration/Override/Surface/Surfaces.rs`
    mirror; `Element/Mountain/Configuration/Generated/Surface/Surfaces.rs`
    currently carries 403 `ProductTile` rows (28 `Native` / 375 `Passthrough`)
    and is not rewritten by overrides. At Water Emit retirement the generated
    table carried 402 rows (28 `Native` / 374 `Passthrough`). At runtime
    `ProviderLookup` prefers `Override::Surfaces::SURFACES` under
    `Surface_Override`, so override rows take precedence over generated rows
    during dispatch; at retirement all 195 generated `VSCodeAPI` `Passthrough`
    rows were covered by the 195-row override table (108 `Discard` / 46 `Native`
    / 41 `Relay`), and the effective `VSCodeAPI` table was 223 rows: 74 `Native`
    (28 generated + 46 override) / 41 `Relay` / 108 `Discard` / 0 `Passthrough`.
    The current Maintain-owned table has 403 generated rows (28 `Native` / 375
    `Passthrough`) and the same 195 override rows, so
    `VSCodeAPI/env/openExternal` remains the one generated `Passthrough` row not
    covered by the override table. Historically, every emitted surface
    (including every authored override row) was gated against `Dictionary.json`
    and the `RouteState.json` product set before anything was written.
    `Emit/Source/Module.md` was a fenced comment block stripped by
    `Hosted::Markdown::Block::FenceBody::Fn`. The checked-in
    `Element/Mountain/Configuration/Generated/Surface/` is now the
    Maintain-owned tree; write it through Maintain Codegen Surface rather than
    hand-editing. When `RouteState.json` carries a `routes` section, the route
    counts (`1175` total, `43` routes, `1080` combinations, `39` profiles, `13`
    overlays, `38` gate) stay typed on `Route::Selection::Struct`; `Emit` wrote
    no route summary JSON, and the Flow, Policy and Reverse tests read the typed
    `Policy::RouteRecord::Rows` owner and typed reverse artifact constants.
    Historically, `Emit/Source/Surface/SurfaceTree/Write_Element.rs`
    (`Write_Element::Fn`) was the explicit generator for the shared per-Element
    TS surface tree
    (`<Element>/Configuration/Generated/{SurfaceTable.ts,Module.ts}`,
    `SurfaceID`/`FindSurface` registry). `SurfaceTree::Elements::Fn()` returned
    an empty list, so `Emit` wrote no shared TypeScript surface tree;
    `Emit/Source/Surface/Wind.rs` was a thin delegate for explicit callers, and
    `Emit::Fn` looped the Elements and skipped absent directories. Each Element
    whose generated tree was written got a
    `<Element>/Configuration/Override/README.md` scaffold when absent; authored
    override files were never overwritten. Generated and override trees were
    tracked.

- **[Mountain][Mountain] ⛰️ Parity Receipt.**

    [Mountain][Mountain] ⛰️'s `ProviderLookup` test suite
    (`Element/Mountain/Test/ProviderLookup/`) writes
    `Target/receipts/Mountain.json` with `status: verified`.
    [Mountain][Mountain] ⛰️ compiles the generated tree behind
    `Surface_Generated` and the override tree behind `Surface_Override`.

- **[Mountain][Mountain] ⛰️ RPC Route Gate.**

    `Element/Mountain/Test/RPC_Route_Gate.rs` gates the generated RPC dispatch.
    `RPC::Generated::Gate::Reporting::Check::Fn` refuses unresolved dispatch,
    missing gap shapes, unclassified `Passthrough` rows or silent nulls. The
    gate resolves every dispatch row and keeps gap shapes explicit.

- **Probe Addon.**

    `Addon` is a napi-rs `cdylib` (`probe.node`) in the research archive; it
    historically compiled `Addon/Probe.ts` with `Compile::Probe!` at build time
    (the macro moved to `Element/Maintain/Compile` as `Compile::Template!`). It
    supplies parameters and owns the event store
    (`globalThis.__WaterNative.record` / `.drain` / `.arm` / `.armed` / `.open`
    / `.flush` plus the libuv exports `uv_handles` / `uv_snapshot`). Events live
    in Rust memory (`Events::Ring::Store`, ring-bounded by `WATER_MAX_EVENTS`).
    They can be persisted to a durable journal
    (`Events::Ledger::Durable::Store::Struct`, bbtree tables over an append-only
    journal) with a live socket line protocol (`WATER_EVENTS_SOCK`,
    `Events::Socket::Live`). With `WATER_HOOKS=libuv` and `WATER_ARMED=1`,
    `Probe.ts` wraps the Node native bindings (`fs`, `spawn_sync`,
    `process_wrap`, `pipe_wrap`, `tcp_wrap`) and records one bounded handle
    snapshot through `uv_snapshot`.

- **Shock Reverse Probe.**

    `Shock` is Splash reversed. An external client resolves
    `webSocketDebuggerUrl` from `/json/list`, connects the inspector WebSocket,
    loads the addon in the target (`createRequire`), and drains events through
    `Runtime.evaluate`. One file per concept (`Resolve`, `Parse`, `Connect`,
    `SendText`, `SendPong`, `ReadText`, `Request`, `Evaluate`, `Call`, `Attach`,
    `Drain`, `Multi`, `MultiDrain`, `Switch`, `Failure`).

- **Two Kinds of Parity.**

    The route partition, the hard gate and the separation of parities are
    defined by the [Water][Water] 💧 route standard. Structural / coverage /
    identity parity is the `Target/Coverage.json` route partition:
    `declared = observed union policySkipped union unobservable union control union gap`,
    with `gap == 0`, `policyMissing == 0` and `unmatched == 0` enforced by
    `Coverage::Coverage::Gate::Check::Fn` (`Water Route --WaterDir <dir>` and
    the `Selfcheck` `route` check). `route/policyMissing` is every
    route-declared surface absent from `Policy.json` `surfaces[].Surface`,
    excluding `control` and `policySkipped`. Behavioural parity is separate: the
    same call and arguments produce the same result, error, chain and state as
    the pinned `VS Code` service. It needs an independent reference (pinned
    `VS Code`) and candidate (emitted Rust or live consumer). Receipts that
    cannot name their reference and candidate cannot claim parity.
    `Replay.json`, `Parity.json`, `Shortcuts.json`, `Differential` and `Oracle`
    are recorded/behavioural evidence, not the structural partition. The
    comparison metadata is recorded in `Target/Parity.json` and
    `Target/receipts/Parity.json`.

- **Coverage Ledger.**

    `Coverage` writes `Target/Coverage.json` with sorted, deduplicated sets
    (`declared` / `emitted` / `observed` / `gap` plus `dictionaryDeclared`,
    `dictionaryObserved`, `schemaDeclared`, `schemaObserved`, `unmatched`,
    `policySkipped`, `unobservable`, `control`) and the `route` partition
    (`declared`, `observed`, `policySkipped`, `unobservable`, `control`, `gap`,
    `unmatched`, `policyMissing`, `counts`). Every route candidate appears
    exactly once. `Coverage::Coverage::Gate::Check::Fn` is the hard gate
    (`route/gap == 0`, `route/policyMissing == 0`, `unmatched == 0`), exposed as
    `Water Route --WaterDir <dir>` and the `Selfcheck` `route` check. Every set
    is a `BTreeSet`, so the output is deterministic.

- **RouteState Ledger.**

    `Flow::RouteState` (`Flow/Source/RouteState.rs`) reads the
    `Target/Coverage.json` route partition, `Target/Policy.json` surfaces,
    optional `Target/Unobservable.json` witnesses, optional
    `Target/Corroboration.json` rows
    (`{Surface, Sources, Independent, Agree,   Witness}`) and any existing
    `Target/RouteState.json` (`promotions`, `demotions`, promoted `ProductTile`
    rows). It writes deterministic `Target/RouteState.json` schema
    `RouteState/0.0.1` with `basis`, `inputs`, `counts`, `states`, `surfaces`,
    `classifications`, `corroboration`, `witnesses`, `policyMissing`,
    `unmatched`, `promotions` and `demotions`. Route-observed rows with
    `Independent:true`, `Agree:true` and non-empty `Sources` become
    `Corroborated`. Observed rows with `Agree:false` become `Gap` with
    classification `Disagreement` and the corroboration `Witness`. Observed rows
    with `Independent:false` stay `Observed`. Classified rows stay `Classified`.
    Malformed rows (empty `Surface`/`Sources`/`Witness`, non-boolean
    `Independent`/`Agree`, duplicate `Surface`) are refused.
    `RouteState::Fn::Fn` preserves an existing promoted `ProductTile` row only
    while the surface is still corroborated (`Independent && Agree`, route
    observed and not in route `gap`) and the existing row carries
    `Corroborated:true`, `Gate:true`, `Product:true` and a non-`DriverCandidate`
    `From`. Existing `promotions`/`demotions` carry forward, and a
    lost-corroboration rebuild is refused as `ProductTile_Corroboration_Lost`
    without rewriting the ledger. `Flow::RouteState::Check::Fn` validates
    row/state/count consistency, corroboration evidence/counts and the product
    boundary. `Promote` refuses `DriverCandidate -> ProductTile` and requires
    corroboration plus gate. `Demote` returns rows to `Gap`. `Emits_Product` is
    true only for `ProductTile`. No unpromoted row is promoted automatically.
    `Emit::Gate::Require::Fn` reads the ledger before any write and refuses
    non-product rows (`RouteState_Missing` / `RouteState_Invalid:<reason>` /
    `Emit refused: Non_Product_Surface: ...`).

- **Reverse Normalization.**

    `Reverse` (research archive) normalizes every observed port 1:1 against
    schema declared names first and dictionary-only surfaces second.
    Historically it wrote `Target/Reverse.json` and Mountain-side stub artifacts
    (`Module.rs` and `Matrix.rs` are retired, and `Target/` is deleted). It
    classifies each surface as `observed`, `emitted`, `declared_only` or
    `unmatched`.

- **Parity Classification.**

    `Parity` replays the recorded harness events against the declared surface
    set. Historically it wrote `Target/Parity.json`, wrote the recorded replay
    separately as `Target/Replay.json`, wrote a deterministic receipt under
    `Target/receipts/Parity.json`, and separated aliases and interface fields
    from the callable declared set. `Parity.json` and the receipt carried
    comparison metadata from `Hosted::Comparison::Pair` (`reference`
    `pinned VS Code`, `candidate` `emitted Rust`, `independent: false`,
    `feasible: false`, `proven: false`, `status: Not_Proven`) and no `replay`
    block. Historically `Parity::Shortcuts` proposed recorded-deterministic
    `Provider: Native` shortcuts (`Target/Shortcuts.json`), and the deleted
    `Emit` promoted those rows into `Surfaces::NATIVE`.

- **Differential Fuzz Receipt.**

    `Parity::Differential` (`Parity/Source/Parity/Differential.rs`) replays a
    deterministic seeded sample of recorded calls against the recorded upstream
    outcome and the generated tile dispatch model. It diffs results, errors and
    chains, and writes `Target/receipts/Differential.json`. Fixed seeds are
    `[459, 7, 20261220]`, primary 459, sample 96 per seed. Sorted `cases`
    records carry `ArgsDigest`, `UpstreamDigest`, `TileDigest`, `Kinds`,
    `Match`, `Digest`, `Seed` and `Surface`, plus per-seed SHA-256 digests. The
    receipt keeps an explicit gap: upstream is recorded
    `Target/Harness/Events.json` rows (no live `VS Code` upstream replay), tiles
    are the generated `Surfaces.rs` dispatch model (not a call into the emitted
    Rust crate), and chains compare recorded stack head and generated tile route
    only. A live upstream-vs-tiles differential remains open.

- **Test-Suite Oracle Receipt.**

    `Parity::Parity::Oracle` (`Parity/Source/Parity/Oracle.rs`) scans the
    vendored `VS Code` tree's `src/vs/workbench/api/test/**` through
    `Policy::Scenario`, `Policy::Corroborate` and `Policy::Test_Source`. It
    digests every test source file with `Hosted::Digest::Bytes::Fn`, summarizes
    `Target/diagnostics.json` through `Typecheck::Typecheck::Summary::Fn` and
    the optional `Target/OracleExecution.json` bounded run through
    `Execution_Summary`. It writes byte-identical `Target/Oracle.json` and
    `Target/receipts/Oracle.json`. The `policy` object encodes the bounded
    Oracle policy: `mode: bounded-mocha-subset`, `supported: true`,
    `subset.scope: src/vs/workbench/api/test/common/**`,
    `subset.execution: OracleExecution.json`, and `fullSuite.supported: false`
    with the Editor harness command, prerequisites and acceptance criteria. A
    `full` receipt with incomplete counts stays bounded with an explicit reason.
    Full `VS Code` test-suite execution requires Editor `node_modules`, `pnpm`
    and the mocha/electron harness and is not claimed.

- **Policy Classification.**

    `Policy` performs deterministic AST call-fact classification of `VS Code`
    API surfaces into `Target/Policy.json`. It records effect and strategy
    policy, observed stack evidence from `Target/Harness/Events.json`, and a
    closure digest. It also records `Policy::Corroborate` rows from `VS Code`
    test files with exact byte/line/column spans. The route gate enforces
    `route/policyMissing == 0`.

- **Research Keys (retired).**

    Historically, `Research/Keys` extracted source keys into the typed
    `Research/Keys/Keys.rs` fixture. It was research/driver only; product crates
    never imported it. The crate and fixture were deleted with the generation
    pipeline on 2026-12-29.

- **Schema Model.**

    The parser lives in [Rest][Rest] ⛱️ (`Rest::Schema`); [Water][Water] 💧
    reaches it through the `Schema` crate's re-export facade, so the
    `Schema::Schema::...` module root stays and item paths follow
    [Rest][Rest] ⛱️'s hierarchy (`Schema::Schema::Shape::Model::Struct`,
    `Schema::Schema::Inventory::Parse::Protocol::Fn`).
    `Schema::Schema::Parse::Fn_With_API::Fn` populates `Model.Types` from
    `vscode.d.ts` (`Schema.json` `types`). `Protocol::Parse` records every
    top-level `*Shape` interface (including `ExtHost*` and digit-suffixed
    `Shape2`) with rich `Host_Method` facts: parameter
    names/types/optionality/rest, `paramTypes`, generic `typeParams`,
    `event`/`register` flags, `return`, `returnNames`, `returnOptionalThenable`
    and `returnVoid`. `Inventory::Parse::Protocol` exposes the same data as
    `shapeSignatures` beside the exact `shapeMethods` lists. The ledgers are
    `Target/Protocol.json` and `Target/Schema.json`.

- **Fixpoint Flow and Gates.** Historically, `Flow` ran `Schema` →
  `Core::Surface::Artifact::Table::Fn` → `Surface` → `Map` → `Emit` (retired) →
  `Coverage` → `Reverse` → `Parity` pass by pass until the digest repeats or the
  pass cap is reached (`Target/Flow.json`; historical output). It records
  `Flow::Flow::Revision` (FileSHA, ParserVersion, ModelRevision, surface
  fingerprints) in `Target/revisions/Latest.json` + `<FileSHA>.json`.
  `Flow::Flow::Docs` writes `Target/Docs/GOALS.md` from
  flow/coverage/parity/receipt numbers. `Selfcheck` runs 13 gates in fixed
  order: `coverage`, `route`, `route_state`, `reverse` and
  `reverse_determinism`, `parity` and `parity_determinism`, `naming`,
  `fixture_round_trip`, `fixture_determinism`, `policy`, `receipts` and `tests`.
  `route` calls `Coverage::Coverage::Gate::Check::Fn(WaterDir)` and fails on
  `route/gap > 0`, `route/policyMissing > 0` or `unmatched > 0`. `route_state`
  calls `Flow::RouteState::Check::Fn(WaterDir)` and validates the R2P2 ledger
  invariants, corroboration evidence and product boundary. It proves `reverse`
  and `parity` are byte-deterministic across two runs, gates emitted identifiers
  and exact map rows against `Schema.json`/`Dictionary.json`, regenerates the
  TypeScript fixtures from the schema and reparses them, checks `Policy.json`
  and `Target/receipts/`, and runs the [Water][Water] 💧 crate test suites via
  cargo metadata (with a `WATER_SELFCHECK_TESTS` recursion guard). It writes
  `Target/Selfcheck.json`. A failing gate is recorded as `ok: false` while the
  sweep continues. The CLI exits 0 when `ok` is true and 1 otherwise.

- **Incremental Revisions.**

    `Flow::Flow::Revision` records `FileSHA` (sha256 over the four schema source
    files), `ParserVersion` (`Schema/0.0.1/oxc-0.163`), `ModelRevision`
    (hex-encoded `Schema.json` bytes) and surface fingerprints. Resume and diff
    report added/removed/changed surfaces.

- **Live Harness.**

    `Harness` composes the whole live run. `Harness::Harness::Supervisor` owns
    argument validation, ephemeral `production` environment, [Rest][Rest] ⛱️
    server cache build/reuse, synthetic extension materialisation, inspector
    ports, node launch, extension-host handshake/activation, probe
    install/attach/switch, drain, durable store merge/export, process-group
    cleanup and log capture. It writes `Target/Harness/Events.json` and
    `Target/Harness/Events.redb`.

- **Procedural Extension.**

    `Extension` builds a runnable `water-probe` extension from
    `Extension/Extension.ts` (Rest-compiled), `Dictionary.json` and
    `Policy.json`. It builds strategy maps (`FuzzSkip`, `Fuzzable`, `Mock`,
    `Sandbox`), generated argument samples from `API.json` (typed from schema
    `API_Params`), schema-derived `languages.register*Provider` call sites for
    the synthetic path, and deterministic sequential fuzz, UI drive and
    synthetic execution in selection order with no wall-clock timeouts,
    deadlines or concurrency.

- **UI Scenarios and Bounded Driver.**

    `Parity::UI::Generate` walks `<Repo>/extensions/*/package.json` contribution
    manifests. It derives one scenario per unique `command`/`menu`/`view` ID,
    dedupes/sorts by `ID`, and writes `Target/UI.json`
    (`{counts,scenarios,source}`). `Extension::Build::Package::Copy_UI::Fn`
    copies `UI.json` to `<Out>/UIScenarios.json` when present in both base and
    synthetic builds. `Extension.ts` loads the copied table, drives at most
    `MaxUIScenarios = 32` safe scenarios by `Kind` with `Step = Scenario.ID`
    (recording `ui/ok` or `ui/fail`), and falls back to the fixed UI sequence
    when no scenario file or scenarios are present. Receipt
    `Target/receipts/UI.json` records the observed scenarios and the missing
    ones.

- **Ephemeral Environments.**

    `Environment` provisions a throwaway, role-scoped **pnpm** environment
    (`development`, `production`, `extension`) from the Editor's `package.json`.
    An up-to-date out directory is reused; otherwise it is wiped and recreated.
    The Editor tree is never modified.

- **In-Process Typecheck.**

    `Typecheck` calls `tsrs` as a library with a custom diagnostic sink and
    writes structured `Target/diagnostics.json`. No CLI process is spawned.

- **Patched Node.**

    `Node` applies the unified patch with `git2` (never `git apply` or a shell
    command), builds with `./configure` / `make` / `make install`, resets and
    cleans the checkout even on failure, and returns `<Prefix>/bin/node`. Two
    patches live under `Node/Patch/`: `Node.patch` (`lib/surveyor.js`, realm
    policy entry and `setupSurveyor` preload) and `Native.patch`
    (`src/water_hook.h` with `WaterNativeRecord` via `dlsym` plus five C++ call
    sites in `node_file.cc`, `process_wrap.cc`, `spawn_sync.cc`, `pipe_wrap.cc`,
    `tcp_wrap.cc`). The custom Node loads `node:surveyor` and the rebuilt
    `probe.node`. The deep C++ call-site rows require a Node rebuild with
    `Native.patch` applied; the JS-level libuv binding rows and addon handle
    snapshot work without it.

- **Compile-Time TypeScript (historical).**

    Historically, `Compile::Probe!` compiled a `.ts` file with **[Rest][Rest] ⛱️
    as a library** at compile time and expanded to the emitted JavaScript string
    literal. No build script, no separate step, no [Rest][Rest] ⛱️ binary. The
    proc macro moved to `Element/Maintain/Compile` as `Compile::Template!` (the
    `Probe` macro was removed); the surviving Water sources retain historical
    `Compile::Probe!` references and are not built by the workspace.

---

## Historical Shape 📊

[Water][Water] 💧 was a Rust Element: `Cargo.toml` declared the
[`Water`][Water] 💧 binary at `Configuration/Source/Binary.rs` and the
`LibraryWater` library at `Configuration/Source/Library.rs`; there was no pnpm
package manifest at the Element root. The archive carries 20 Cargo manifests
(the root crate plus 19 research crates); the standalone `Research/Keys` crate
is deleted, and `Element/Water` is excluded from the root Cargo workspace.

| Attribute       | Historical value                                                                                                                                                                                                                                                                                                        |
| --------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Language        | Rust (edition 2024), with TypeScript assets historically compiled by [Rest][Rest] ⛱️                                                                                                                                                                                                                                    |
| Crate targets   | `LibraryWater` (rlib) at `Configuration/Source/Library.rs`; [`Water`][Water] 💧 (bin) at `Configuration/Source/Binary.rs` (research archive, excluded from the workspace)                                                                                                                                               |
| Source          | `Configuration/Source` holds 16 module directories and 35 top-level `.rs` files (99 `.rs` files total)                                                                                                                                                                                                                  |
| Model           | `Fabric → Weave → Strand → Seep → Tile → Layer → Water → Splash`                                                                                                                                                                                                                                                        |
| Repository      | Historical research output: `Target/Water.redb` plus `Target/Tile/<Route>/<slug>.json` projections, sealed by SHA-256; `Target/` is deleted                                                                                                                                                                             |
| Owned ledgers   | Historical research outputs: `Target/Coverage.json`, `Target/Policy.json`, `Target/Unobservable.json`, `Target/RouteState.json`, `Target/Replay.json`, `Target/Parity.json`; `Target/` is deleted                                                                                                                       |
| Shared identity | Historical research output `Target/SurfaceTable.{json,rs,ts}` written by `Core::Surface::Artifact::Table::Fn`                                                                                                                                                                                                           |
| Generated trees | Historical Water Emit outputs; Maintain Codegen Surface/Protocol/LanguageFeatureSurface own `Element/Mountain/Configuration/Generated/Surface/`, `Element/Mountain/Configuration/Override/Surface/`, `Element/Vine/Configuration/Generated/` and `Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts` today |
| CLI             | 28 historical verbs (`Configuration/Source/CLI/Verb.rs`; research archive, excluded from the workspace)                                                                                                                                                                                                                 |

The checked-in Maintain-owned generated trees carry:

| Element                          | Root                                                | Files                                                                                                                              | Rows                                                                                                                                                    |
| -------------------------------- | --------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [Mountain][Mountain] ⛰️          | `Element/Mountain/Configuration/Generated/Surface/` | 5 `.rs` files (`Contract.rs`, `Surfaces.rs`, `RPC.rs`, `Module.rs`, `ILanguageFeaturesService.rs`)                                 | 403 surface rows (28 `Native` / 375 `Passthrough`), 28 `NATIVE` handlers; `RPC.rs` 172 handler rows / 1037 method rows / 565 dispatch rows / 3 gap rows |
| [Mountain][Mountain] ⛰️ override | `Element/Mountain/Configuration/Override/Surface/`  | 1 file: `Surfaces.rs` mirror (Maintain Codegen Surface)                                                                            | 195 rows (108 `Discard` / 46 `Native` / 41 `Relay`)                                                                                                     |
| [Vine][Vine] 🌿                  | `Element/Vine/Configuration/Generated/`             | 3 generated files (`RPC.rs`, `Module.rs`, `Protocol.proto`)                                                                        | 172 handler rows, 172 proto RPCs                                                                                                                        |
| [Cocoon][Cocoon] 🦋              | —                                                   | no Water generated tree; Maintain Codegen MainThreadProtocol owns `Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts` | 89 shapes / 565 methods (565 `Relay` / 0 `Upstream`)                                                                                                    |

> Water Emit's frozen migration baseline (historical) was 409 `.rs` files, 402
> surface rows (28 `Native` / 374 `Passthrough`), 402 per-surface tile modules,
> `Matrix.rs`, `Route.rs` (176 rows) and an override tree of 4 files including
> `Module.rs` and `Matrix.rs`. Generation is retired (2026-12-29): the Water CLI
> and Emit crate are deleted and `Element/Water/Target/**` is gone; Maintain
> Codegen Surface/Protocol/LanguageFeatureSurface and Maintain Codegen
> MainThreadProtocol own the trees today (see
> `Documentation/GitHub/Architecture.md`).

The historical ledgers and inputs carried (the `Target/` directory is deleted):

| Input        | Historical value                                                                                                                                                                            |
| ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Map          | `Target/Map/Mountain.json`: 403 exact rows, route [Mountain][Mountain] ⛰️                                                                                                                   |
| Dictionary   | `Target/Dictionary.json`: 403 unique surfaces                                                                                                                                               |
| Schema       | `Target/Schema.json`: 1 interface, 35 methods, 156 API functions; 306 interfaces, 123 classes, 65 enums, 20 aliases, 15 namespaces, 93 variables, 156 functions and 55 events under `types` |
| Protocol     | `Target/Protocol.json`: 171 shapes, 173 shape signatures, 1017 `$` methods, 109 `$register*` methods and 170 proxy identifiers                                                              |
| Fabric       | `Target/Fabric.json`: 254 members, 15 namespaces, 437 ports, 436 wires, 171 shapes and 1 weave                                                                                              |
| Route counts | `Policy::RouteRecord::Rows`: 1175 total, 43 routes, 1080 combinations (120 valid / 960 invalid), 39 profiles, 13 overlays, 38 gate and 7 reverse artifacts                                  |

> [!NOTE] **Historical Target outputs and generated docs.** `Target/` was build
> output, not checked-in source, and is deleted with the 2026-12-29 retirement:
> `Target/Docs/GOALS.md` was written by `Flow::Flow::Docs` (and the `Water Docs`
> CLI) from the flow, coverage, parity and parity-receipt ledgers;
> `Target/{Flow,Parity,Oracle,RouteState,Coverage,Reverse,Policy}.json`,
> `Target/SurfaceTable.{json,rs,ts}`, `Target/Protocol.json` and
> `Target/Schema.json` were written by the matching [`Water`][Water] 💧
> commands. Do not hand-edit them; historically `Water Flow` (which also wrote
> `GOALS.md`) or `Water Docs --DocsDir <dir>` refreshed the docs.
> `Flow::Flow::Docs::Text::Fn` is numbers-only by contract (fixed headings, no
> paths, links or timestamps).
>
> `Target/` was gitignored build output; the checked-in generated trees are the
> stable artifacts, now owned by Maintain Codegen Surface/Protocol/
> LanguageFeatureSurface and Maintain Codegen MainThreadProtocol. Historically
> they were written with `Water Emit` and verified with `Water Emit --Check`;
> the Water Emit crate is deleted.

---

## Research Keys 🔑 (retired)

Historically, `Research/Keys/` was a standalone `ResearchKeys` crate
(`[workspace]` opt-out, outside the Land workspace) that derived the typed
research/driver `Keys` fixture from the existing `Target` ledgers
(`Target/Protocol.json`, `Target/Schema.json`, `Target/Dictionary.json`,
`Target/Policy.json`, `Target/Map/Mountain.json`) - never from VS Code
TypeScript directly and never into a product tree. The fixture was
`Research/Keys/Keys.rs`, 3,665 rows / 11 kinds (`RPC/Shape` 173, `RPC/Proxy` 89,
`RPC/Register` 114, `RPC/Event` 101, `RPC/Method` 848, `API/Type` 799,
`API/Function` 150, `API/Provider` 35, `Dictionary/Surface` 403,
`Policy/Surface` 550, `Map/Tile` 403); every row carried
`Provenance: source-key`, `Gate: Research/Keys` and `Source: Target/...`. The
generator reported total, per-kind and per-source counts plus the SHA-256 of the
written `Keys.rs`; no JSON duplicate was emitted, and generation was
deterministic. The crate shipped `Research/Keys/Test/Keys.rs` and
`Research/Keys/Test/Boundary.rs` for deterministic generation, typed checked-in
fixture parity, missing/malformed ledger refusal and the product/research
boundary. The fixture was research/driver only and never product truth; product
crates never depended on or imported it. `Element/Water/Research/Keys/` was
deleted with the generation pipeline on 2026-12-29; `Element/Water/Research.md`
records the preserved-asset inventory and justification.

---

## Boundaries 🚧

- **Owned ledgers (historical).** Historically, [Water][Water] 💧 owned the
  route partition and parity ledgers at `Target/Coverage.json`,
  `Target/Policy.json`, `Target/Unobservable.json`, `Target/RouteState.json`,
  `Target/Replay.json` and `Target/Parity.json`, plus the typed
  `Research/Keys/Keys.rs` fixture. `Target/` and `Research/Keys/` are deleted.
  It read parsed ledgers and observations; it never wrote
  [Mountain][Mountain] ⛰️ `Source/**` or a local classification.
- **Generated trees only (historical).** Historically, [Water][Water] 💧 wrote
  `Element/Mountain/Configuration/Generated/Surface/`,
  `Element/Mountain/Configuration/Override/Surface/`,
  `Element/Vine/Configuration/Generated/` and
  `Element/Cocoon/Configuration/Generated/`. Maintain Codegen Surface, Protocol,
  LanguageFeatureSurface and MainThreadProtocol own those trees today.
  [Mountain][Mountain] ⛰️ owns its source, policy, state and health monitor;
  [Mountain][Mountain] ⛰️ compiles the generated tree behind `Surface_Generated`
  and the override tree behind `Surface_Override`; [Vine][Vine] 🌿 and
  [Cocoon][Cocoon] 🦋 compile the Maintain-owned generated trees behind
  `Surface_Generated`. Runtime lookup prefers the override table.
- **[Rest][Rest] ⛱️ owns the compiled VS Code tree.** [Water][Water] 💧's
  `Schema` research crate reached the schema parser through the re-export facade
  (`Rest::Schema`) and read [Rest][Rest] ⛱️'s declared fact tables under
  `Element/Rest/Generated/Fact/` when present. [Water][Water] 💧 never compiled
  or owned the `VS Code` tree.
- **[Wind][Wind] 🍃 and [Sky][Sky] 🌌.** [Wind][Wind] 🍃 owns its route manifest
  at `Element/Wind/Source/Configuration/Route.ts` and
  `Element/Wind/Source/Configuration/RouteCatalog.ts`; [Sky][Sky] 🌌 consumes it
  through `@codeeditorland/wind`. Historically [Water][Water] 💧 wrote no shared
  TypeScript surface tree because `SurfaceTree::Elements::Fn()` returned an
  empty list.
- **[Cocoon][Cocoon] 🦋 and [Vine][Vine] 🌿.** [Cocoon][Cocoon] 🦋 and
  [Vine][Vine] 🌿 compile the Maintain-owned generated protocol and RPC rows.
  The [Vine][Vine] 🌿 gRPC contract is loopback-only, token-authenticated and
  optionally TLS-wrapped.
- **[Common][Common] 🧑🏻‍🏭.** [Common][Common] 🧑🏻‍🏭 historically supplied
  `ProviderType::Enum` and shared schema types for the FeatureSurface map.
  [SideCar][SideCar] 🚃 receives the patched Node binary from `Node`.
  [Maintain][Maintain] 💪🏻 owns the build, update and format CLI.
- **Telemetry.** Telemetry is OTLP-only and dev-opt-in. [Water][Water] 💧 emits
  no telemetry spans; its probe events were local ledger data.
- **Builds and outputs.** Builds are single-Variant through
  `Maintain Build --Variant <name>`; the surviving [Water][Water] 💧 research
  crates are excluded from the workspace and are not built by it. `Target/` is
  build output and is gitignored; the historical ledgers were written by the
  matching [`Water`][Water] 💧 command rather than by hand.

### Product Boundary 🛡️

- **Research Keys boundary (historical).** Product `Cargo.toml`, `Source`,
  `Generated` and `Override` trees never referenced `ResearchKeys`,
  `Research/Keys`, `Keys.json`, `Keys.rs` or `Classification.json`; there was no
  product `pub use` facade and no local `Classification.json` or
  `RouteState.json` under `Element/Mountain/Configuration/`. `Research/Keys/` is
  deleted. Historically `Mountain::RPC::Gate` read [Water][Water] 💧's
  `Target/Coverage.json` route; `Target/` is deleted.
- **Emit product gate (retired).** Historically, `Emit::Gate::Require::Fn` read
  `RouteState.json` (or `Target/RouteState.json`), required schema
  `RouteState/0.0.1` and corroborated `ProductTile` rows, refused
  `DriverCandidate -> ProductTile` and refused any non-product row before a
  write. `Emit` filtered source-derived rows to the product set so
  `DriverCandidate`, `Classified`, `Observed`, unobservable and policy-skipped
  surfaces never reached the product tree. The Emit crate is deleted.
- **RouteState corroboration (historical research contract).** Optional
  `Target/Corroboration.json` mapped independent agreeing observed rows to
  `Corroborated` and disagreeing rows to `Gap`/`Disagreement`; historical
  `Water Route --Promote` promoted corroborated rows and `RouteState::Fn::Fn`
  preserved promoted `ProductTile` rows while corroborated, gated and not in the
  gap, refusing `ProductTile_Corroboration_Lost` otherwise.
  [Mountain][Mountain] ⛰️'s `Boundary` counts a `ProductTile` as corroborated
  when it is in `states.Corroborated` or carries a `promotions` entry with
  `Corroborated && Gate && To == "ProductTile"` (the `Promoted` set, checked in
  `Element/Mountain/Configuration/Source/Boundary/Report.rs`).

---

## Core Architecture Principles 🏗️

| Principle                      | Description                                                                                                                                                                                                                                                                                                            | Key Components                                                |
| ------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------- |
| **VS Code Names Everything**   | `VS Code` is the only naming authority. `surface` = `VSCodeAPI/<namespace>/<method>` or `ExtHostRPC/<Shape>/$method`, `tile` = `Mountain/<surface>`, historical generated file = `Element/Mountain/Configuration/Generated/Surface/<surface>.rs` (per-surface modules retired; Maintain Codegen owns the fixed files). | `Token`, `Map`, `Surface` (retired), `Emit` (retired)         |
| **All JavaScript Is Compiled** | Every `.ts`/`.js` included, parsed, read, ingested or run from Rust is compiled by [**Rest**][Rest] ⛱️ and lives beside the `.rs` file that uses it. No JavaScript expression is built in Rust.                                                                                                                        | `Compile` (moved to Maintain), `Addon`, `Script`, `Extension` |
| **Parameters Are Data**        | Parameters cross the boundary as data (`globalThis.__WaterParams`, CDP `Runtime.callFunctionOn` arguments); the code is compiled TypeScript.                                                                                                                                                                           | `Events::Parameters`, `Shock`, `Addon`                        |
| **Deterministic Repository**   | Path is identity; canonical JSON sealed by SHA-256; idempotent upserts; sorted `BTreeSet` outputs; `Digest_Conflict` on two different digests for one key.                                                                                                                                                             | `Repository`, `Seal`, `Coverage`, `Parity`                    |
| **Two-Way Reconciliation**     | Historically, forward generation and reverse observation met in one ledger. The loop ran until the digest stopped moving; the forward emit stage is retired.                                                                                                                                                           | `Flow`, `Coverage`, `Reverse`, `Parity`                       |
| **Parity-Proven Native**       | `Parity::Shortcuts` proposed `Provider: Native` only for `Pure` surfaces with deterministic recorded samples; the deleted `Emit` emitted them into `Surfaces::NATIVE`; authored overrides still win.                                                                                                                   | `Parity`, `Emit` (retired)                                    |
| **Explicit Refusal**           | Every module documents what it refuses and returns a named error instead of guessing or silently dropping a row.                                                                                                                                                                                                       | All crates                                                    |

---

## System Architecture 🏗️

```mermaid
graph LR
    classDef forward  fill:#d4f5d4,stroke:#27ae60,stroke-width:1px,color:#0a3a0a;
    classDef reverse  fill:#e0f0ff,stroke:#2471a3,stroke-width:1px,color:#001030;
    classDef ledger   fill:#fff3c0,stroke:#f39c12,stroke-width:1px,color:#5a3e00;
    classDef live     fill:#f0d0ff,stroke:#9b59b6,stroke-width:1px,color:#2c0050;
    classDef external fill:#ebebeb,stroke:#888,stroke-width:1px,stroke-dasharray:5 5,color:#333;

    subgraph FORWARD["Forward (retired) - historical Declaration to Generated Tree"]
        Schema["Schema facade - Rest's languageFeatures.ts + extHost.api.impl.ts parser"]:::forward
        Surface["Surface (retired) - ProviderType → VSCodeAPI/languages/*"]:::forward
        Map["Map - schema surface ↔ Tile"]:::forward
        Emit["Emit (retired) - Mountain generated and override trees"]:::forward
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

    Editor["Editor checkout - Land Dependency/Microsoft/Dependency/Editor"]:::external
    Mountain["Mountain ⛰️ - Maintain-owned generated and override trees"]:::external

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

**Connection paths (historical):**

| Path                                                          | Protocol / Mechanism                                                                                     | Use Case                                                                          |
| ------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------- |
| [Editor][Editor] 💻 📄 → [Water][Water] 💧 (forward, retired) | Source parse + [Rest][Rest] ⛱️ library                                                                   | Schema, surface map, policy and generated tree                                    |
| [Water][Water] 💧 → [Mountain][Mountain] ⛰️ (historical)      | `Element/Mountain/Configuration/Generated/Surface/` + `Element/Mountain/Configuration/Override/Surface/` | Generated row table, contract runtime and authored overrides (now Maintain-owned) |
| Harness 💧 → [Rest][Rest] ⛱️                                  | In-process library call                                                                                  | Server build or reuse for the live run                                            |
| Harness 💧 → Node 💻                                          | `node --inspect` + inspector                                                                             | Launch the server and extension host under the inspector                          |
| Shock 💧 → Addon 🔌                                           | CDP `Runtime.evaluate`                                                                                   | Load `probe.node`, switch, call and drain events                                  |
| Addon 🔌 → Events 💧                                          | In-process Rust memory + journal                                                                         | Ring-bounded event store and durable ledger                                       |
| Events 💧 → Splash 💧                                         | Drained JSON                                                                                             | Reverse normalization, parity and coverage                                        |
| Flow 💧 → Selfcheck 💧                                        | Library calls                                                                                            | Fixpoint digest and determinism gates                                             |

---

## Key Components 🧩

| Component       | Path                                          | Description                                                                                                                                                                                                                                                                                                                                                                             |
| --------------- | --------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Library Entry   | `Configuration/Source/Library.rs`             | Declares the [Water][Water] 💧 modules and historically re-exported the generator/probe crates under their `LibraryWater::*` names; research archive, not built by the workspace.                                                                                                                                                                                                       |
| CLI             | `Configuration/Source/Binary.rs`              | [`Water`][Water] 💧 CLI (historical research source): `Demo`, `VSCode`, `Shock`, `Switch`, `Drain`, `Map`, `Dictionary`, `SurfaceTable`, `Emit` (retired), `Environment`, `Typecheck`, `Surface` (retired), `Schema`, `Coverage`, `Route`, `Corroborate`, `RouteState`, `Routes`, `Reverse`, `Parity`, `Flow`, `Selfcheck`, `Docs`, `Node`, `Harness`, `NodeBuild`, `Policy`, `Oracle`. |
| Fabric Model    | `Configuration/Source/Fabric.rs`              | Ports, wires and weaves; `Legal`, `Enumerate`, `Strand`.                                                                                                                                                                                                                                                                                                                                |
| Wafer / Tile    | `Configuration/Source/Wafer.rs`, `Tile.rs`    | Development working row and durable repository row; state machine transitions.                                                                                                                                                                                                                                                                                                          |
| Splash          | `Configuration/Source/Splash.rs`              | `Diff`, `Promote` and one full `Run` pass.                                                                                                                                                                                                                                                                                                                                              |
| Repository      | `Configuration/Source/Repository.rs`          | Path mapping, canonical JSON write/read and the CRDT `Merge` rule.                                                                                                                                                                                                                                                                                                                      |
| Seep / Layer    | `Configuration/Source/Seep.rs`, `Layer.rs`    | Hop validation and the layer chain (precedence tens, collision refusal).                                                                                                                                                                                                                                                                                                                |
| Profile / Event | `Configuration/Source/Profile.rs`, `Event.rs` | In/out calls, bytes, latency percentiles, error count and digest.                                                                                                                                                                                                                                                                                                                       |
| VSCode Adapter  | `Configuration/Source/VSCode.rs`              | Parses `vscode.d.ts`, `extHost.protocol.ts`, extension manifests and contrib areas into a `Fabric`.                                                                                                                                                                                                                                                                                     |
| Token           | `Configuration/Source/Token.rs`               | PascalCase splitting, plural-tolerant token equality, whole-name keys (logic lives in `Lexical`).                                                                                                                                                                                                                                                                                       |
| Core            | `Core/` (`Core`)                              | Light generation core (research archive): `Home`, `Input` (`Schema`/`Dictionary`/`Events`/`Rows`), `Join`, `Surface` identity owner + `Core::Surface::Artifact::Table::Fn` (historical `Target/SurfaceTable.{json,rs,ts}`), plus `Map`, `Surface` (retired), `Emit` (retired), `Token`.                                                                                                 |
| Map             | `Map/` (`Map`)                                | Schema surface name map (`Target/Map/Mountain.json`; 403 exact rows, no fuzzy matching; historical output).                                                                                                                                                                                                                                                                             |
| Surface         | `Surface/` (`Surface`)                        | Retired and deleted: historically the typed FeatureSurface map (`Element/Mountain/Configuration/Generated/Surface/<Interface>.rs`); `Core::Surface` owns identity. Maintain Codegen LanguageFeatureSurface owns the map now.                                                                                                                                                            |
| Emit            | `Emit/` (`Emit`)                              | Retired and deleted: historically the [Mountain][Mountain] ⛰️ generated tree (`Contract`, `Surfaces` + `NATIVE`, `Module`, `Matrix`, per-surface, `RPC`, `Route`), the `Override/Surface/` overlay and the explicit `SurfaceTree::Write_Element::Fn` generator; `SurfaceTree::Elements::Fn()` was empty, so no shared `SurfaceTable.ts`/`Module.ts` tree was emitted.                   |
| Shock           | `Shock/` (`Shock`)                            | Probe from the outside: inspector resolve, connect, attach, call, drain, switch.                                                                                                                                                                                                                                                                                                        |
| Environment     | `Environment/` (`Environment`)                | Ephemeral, role-scoped pnpm environments.                                                                                                                                                                                                                                                                                                                                               |
| Typecheck       | `Typecheck/` (`Typecheck`)                    | In-process `tsrs` type-checking with structured diagnostics.                                                                                                                                                                                                                                                                                                                            |
| Harness         | `Harness/` (`Harness`)                        | Live `VS Code` server orchestration; `Supervisor` owns env, server cache, inspector ports, attach/switch/activation, drain, store merge/export and process-group cleanup.                                                                                                                                                                                                               |
| Node            | `Node/` (`Node`)                              | Node patch apply (`git2`), build and provision.                                                                                                                                                                                                                                                                                                                                         |
| Schema          | `Schema/` (`Schema`)                          | Re-export facade over [Rest][Rest] ⛱️'s `Rest::Schema` parser: `languageFeatures.ts` + `extHost.api.impl.ts` + `vscode.d.ts` `types` inventory and `extHost.protocol.ts` shape signatures (`Host_Method`, `Shape_Signatures`); the parser files live in `Element/Rest/Configuration/Source/Schema.rs` and `Element/Rest/Configuration/Source/Schema/**`.                                |
| Coverage        | `Coverage/` (`Coverage`)                      | Declared/emitted/observed/gap ledger (`Target/Coverage.json`; historical output).                                                                                                                                                                                                                                                                                                       |
| Reverse         | `Reverse/` (`Reverse`)                        | Observed-to-schema normalization, `Target/Reverse.json`, historical [Mountain][Mountain] ⛰️ stubs (`Module.rs`/`Matrix.rs` retired).                                                                                                                                                                                                                                                    |
| Parity          | `Parity/` (`Parity`)                          | Replay parity classification (`Target/Parity.json`), receipts (`Target/receipts/Parity.json`), `Replay`, `Shortcuts` (`Target/Shortcuts.json`), `Differential`, `UI`, `CrossProcess` and the bounded test-suite `Oracle` (`Target/Oracle.json` + `Target/receipts/Oracle.json`).                                                                                                        |
| Policy          | `Policy/` (`Policy`)                          | Deterministic AST call-fact classification (`Target/Policy.json`) and `Corroborate` test-span evidence.                                                                                                                                                                                                                                                                                 |
| Flow            | `Flow/` (`Flow`)                              | Two-way fixpoint (`Target/Flow.json`), `Docs` (`Target/Docs/GOALS.md`), `Revision` (`Target/revisions/*.json`) and `Selfcheck` (`Target/Selfcheck.json`); the emit stage is retired.                                                                                                                                                                                                    |
| Events          | `Events/` (`Events`)                          | Probe memory: `Row`, ring `Store`, `Armed`, durable bbtree journal (`Durable`), live socket protocol (`Live`), `Parameters`, `Serialize`.                                                                                                                                                                                                                                               |
| Addon           | `Addon/` (`probe.node`)                       | napi-rs shell over `Events`: install, record, drain, open, flush; historical `Compile::Probe!` references remain in the archive.                                                                                                                                                                                                                                                        |
| Compile         | `Compile/` (proc macro)                       | Moved to `Element/Maintain/Compile` as `Compile::Template!`; deleted from Water.                                                                                                                                                                                                                                                                                                        |
| Script          | `Script/` (`Script`)                          | Injected scripts as separate `.ts` files historically compiled by [Rest][Rest] ⛱️ (`Attach`, `Call`, `Drain`, `Switch`).                                                                                                                                                                                                                                                                |
| Extension       | `Extension/` (`Extension`)                    | Procedural reverse-probe extension and synthetic provider call sites.                                                                                                                                                                                                                                                                                                                   |
| Example         | `Example/`                                    | Miniature demo fabrics and record/passthrough examples.                                                                                                                                                                                                                                                                                                                                 |

---

## Crates 🧩

Paths are relative to the [Water][Water] 💧 Element root. `Surface`, `Emit` and
`Compile` are retired; the remaining crates are a research archive excluded from
the Cargo workspace and are not built by it.

| Crate                                 | Path                                      | Role                                                                                                                                                                                                                                                                                                        |
| ------------------------------------- | ----------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [`Water`][Water] 💧                   | `.`                                       | [Water][Water] itself (rlib + bin): model, unit, repository, Splash loop, CLI and `LibraryWater::*` re-exports; research archive, excluded from the workspace.                                                                                                                                              |
| `Core`                                | `Core/`                                   | Light generation core (research archive): `Home`, `Input` shared readers, `Join`, `Surface` identity + `Core::Surface::Artifact::Table::Fn`; historically re-exported `Map`/`Surface`/`Emit`/`Token`.                                                                                                       |
| `Map`                                 | `Map/`                                    | Schema surface name map (`Target/Map/Mountain.json`; 403 exact rows; historical output).                                                                                                                                                                                                                    |
| `Surface`                             | `Surface/`                                | Retired and deleted: historically the typed FeatureSurface map (`Element/Mountain/Configuration/Generated/Surface/<Interface>.rs`); `Core::Surface` owned identity. Maintain Codegen LanguageFeatureSurface owns it now.                                                                                    |
| `Emit`                                | `Emit/`                                   | Retired and deleted: historically the [Mountain][Mountain] ⛰️ generated tree (`Contract`, `Surfaces`+`NATIVE`, `Module`, `Matrix`, `RPC`, `Route`), the `Override/Surface/` overlay and the explicit `SurfaceTree::Write_Element::Fn` generator (`Elements::Fn()` empty).                                   |
| `Shock`                               | `Shock/`                                  | The probe from the outside (inspector attach, call, drain, switch).                                                                                                                                                                                                                                         |
| `Environment`                         | `Environment/`                            | Ephemeral, role-scoped pnpm environments.                                                                                                                                                                                                                                                                   |
| `Typecheck`                           | `Typecheck/`                              | `tsrs` in-process type-checking.                                                                                                                                                                                                                                                                            |
| `Harness`                             | `Harness/`                                | End-to-end live `VS Code` server run; `Supervisor` owns the loop and returns drained events JSON.                                                                                                                                                                                                           |
| `Node`                                | `Node/`                                   | Apply the Node patch with `git2`, build, reset and provision `<Prefix>/bin/node`.                                                                                                                                                                                                                           |
| `Schema`                              | `Schema/`                                 | Re-export facade over `Rest::Schema` (parser lives in `Element/Rest/Configuration/Source/Schema.rs` + `Element/Rest/Configuration/Source/Schema/**`): `languageFeatures.ts` + `extHost.api.impl.ts` + `vscode.d.ts` `types` and `extHost.protocol.ts` shape signatures (`Host_Method`, `Shape_Signatures`). |
| `Coverage`                            | `Coverage/`                               | Declared/emitted/observed/gap coverage ledger (`Target/Coverage.json`; historical output).                                                                                                                                                                                                                  |
| `Reverse`                             | `Reverse/`                                | Observed-to-schema normalization, `Target/Reverse.json` and historical Mountain-side stubs (`Module.rs`/`Matrix.rs` retired).                                                                                                                                                                               |
| `Parity`                              | `Parity/`                                 | Replay parity classification (`Target/Parity.json`), receipts, `Replay`, `Shortcuts` (`Target/Shortcuts.json`), `Differential`, `UI`, `CrossProcess` and `Oracle` (`Target/Oracle.json`, `Target/receipts/Oracle.json`).                                                                                    |
| `Policy`                              | `Policy/`                                 | Deterministic AST call-fact classification (`Target/Policy.json`) and `Corroborate` test-span evidence.                                                                                                                                                                                                     |
| `Flow`                                | `Flow/`                                   | Two-way fixpoint (`Target/Flow.json`), `Docs`, `Revision` and selfcheck gates (`Target/Selfcheck.json`); the emit stage is retired.                                                                                                                                                                         |
| `Events`                              | `Events/`                                 | Probe memory: `Row`, `Store`, `Armed`, durable journal (`Durable`), live socket (`Live`), `Parameters`.                                                                                                                                                                                                     |
| `Addon`                               | `Addon/`                                  | napi-rs `cdylib` (`probe.node`): one file per concept plus `Probe.ts` and `build.rs`; historical `Compile::Probe!` references remain in the archive.                                                                                                                                                        |
| `Compile`                             | `Compile/`                                | Moved to `Element/Maintain/Compile` as `Compile::Template!`; deleted from Water.                                                                                                                                                                                                                            |
| `Script`                              | `Script/`                                 | Injected scripts (`Attach`, `Call`, `Drain`, `Switch`) as `.ts` files historically compiled by [Rest][Rest] ⛱️.                                                                                                                                                                                             |
| `Extension`                           | `Extension/`                              | Procedural reverse-probe extension, policy strategy maps, typed args from `API.json`, synthetic providers.                                                                                                                                                                                                  |
| `ExampleRecord`, `ExamplePassthrough` | `Example/Record/`, `Example/Passthrough/` | Example crates for the recorded and passthrough paths.                                                                                                                                                                                                                                                      |

Historically, the [`Water`][Water] 💧 model crate (`Configuration/Source`) and
the `Core`, `Map`, `Surface` and `Emit` crates carried no [`Rest`][Rest] ⛱️ or
napi dependency; `Surface` and `Emit` are deleted. `Schema` is a re-export
facade over [Rest][Rest] ⛱️'s schema parser (`Rest::Schema`), `Policy` uses
[Rest][Rest] ⛱️'s parser helpers, and the addon is the only native edge. The
surviving crates are a research archive excluded from the workspace.

---

## How the Probe Works 🔌

- `Probe.ts` is thin: no file operations, no buffers, no JSON. The addon
  supplies parameters (`globalThis.__WaterParams`: `MaxDepth`, `MaxEvents`,
  `Flow`, `ProbePath`, `PID`, `Surface`, `Hook`, `Weave`) and owns the store
  (`globalThis.__WaterNative.record` / `.drain` / `.arm` / `.armed` / `.open` /
  `.flush`). The probe wraps `vscode` (Proxy), Node builtins,
  `RPCProtocol._remoteCall` and `child_process`, tracks the stack with
  `AsyncLocalStorage`, records re-entry and forwards child events over
  `process.send`.
- Events live in Rust memory (`Events::Ring::Store::Fn`, ring-bounded by
  `WATER_MAX_EVENTS`); children forward to the parent; `drain` serializes with
  `serde_json`. `Events::Ledger::Durable::Store::Struct` adds an append-only
  journal with bbtree tables over it, exposed through the `Open` / `Flush` napi
  exports and the `WATER_EVENTS_SOCK` live socket line protocol
  (`Harness::Harness::Output::Live` feeds the durable store).
- Shock (outside) attaches to one or more inspector/CDP endpoints, loads the
  addon in the target (`require(probe.node)` / `createRequire`), resumes the
  debugger, and drains the memory events via `Runtime.evaluate` → `Water Drain`.
- Parameters are derivable: `Events::Parameters::Derive::Fn(Port, ProbePath)`
  builds them from a Fabric's surface list;
  `Events::Parameters::Fn::Fn(ProbePath)` reads `WATER_MAX_DEPTH`,
  `WATER_MAX_EVENTS`, `WATER_FLOW`, `WATER_SURFACES`, `WATER_HOOKS`,
  `WATER_WEAVE`.

---

## Project Structure 🗺️

```text
Water/ (research archive, excluded from the Cargo workspace)
├── Configuration/
│   ├── Build.rs
│   └── Source/                 # Water crate root, model, unit, repository, CLI
│       ├── Library.rs          # Module index and LibraryWater::* re-exports
│       ├── Binary.rs           # Water CLI (clap)
│       ├── Atom.rs / Port.rs / Role.rs / Wire.rs / Weave.rs / Fabric.rs
│       ├── Wafer.rs            # Development working row and transitions
│       ├── Tile.rs             # Durable repository row
│       ├── State.rs            # Tile states
│       ├── Layer.rs / LayerKind.rs
│       ├── Seep.rs
│       ├── Splash.rs           # Diff, Promote, Run
│       ├── Repository.rs       # Path, Read, Merge, Write, redb tables
│       ├── Profile.rs
│       ├── Promoter.rs
│       ├── Gap.rs / Receipt.rs / Report.rs / Seal.rs / Event.rs
│       ├── VSCode.rs
│       └── Token.rs            # Token helpers (logic in Lexical)
├── Core/
│   └── Source/                 # Home, Input, Join, Surface
├── Map/                        # Schema surface name map
├── Schema/                     # Re-export facade over Rest::Schema
├── Policy/                     # AST call-fact classification + Corroborate
├── Coverage/                   # Declared/emitted/observed/gap ledger
├── Reverse/                    # Normalization and historical stubs
├── Parity/                     # Replay parity, receipts, Shortcuts, Differential, Oracle, UI
├── Flow/                       # Flow, Docs, Revision, Selfcheck
├── Shock/                      # Inspector resolve/connect/attach/call/drain/switch
├── Harness/                    # Live orchestration + Supervisor + Live socket
├── Environment/                # Ephemeral pnpm envs
├── Typecheck/                  # tsrs in-process typecheck
├── Node/                       # Patch, build, provision Node
│   ├── Build.rs
│   └── Patch/
│       ├── Node.patch
│       └── Native.patch
├── Events/                     # Probe memory, Durable journal, Live socket
├── Addon/                      # probe.node (napi-rs) + Probe.ts
├── Script/                     # Attach/Call/Drain/Switch .ts compiled by Rest
├── Extension/                  # Procedural extension + Synthetic
├── Example/                    # Record / Passthrough examples
├── Test/Assembly.rs
├── Documentation/
├── Cargo.toml
└── README.md
```

Retired and deleted from this tree: `Surface/`, `Emit/`, `Compile/` (moved to
`Element/Maintain/Compile`), `Override/Surface/`, `Research/Keys/`, `Target/`
and `Generated/`.

---

## In the Land Project 🔌

Historically, [**Water**][Water] 💧 was the generation, probing and
reconciliation layer of the [**Land**][Land] 🏞️ Code Editor. It read the
vendored `VS Code` tree, produced the generated rows and overlays that
[**Mountain**][Mountain] ⛰️ compiles, probed a live server started by
[**Rest**][Rest] ⛱️ and [**SideCar**][SideCar] 🚃, and kept the declared /
emitted / observed ledger deterministic so the loop could converge. Generation
is retired (2026-12-29); the surviving tree is a research archive excluded from
the Cargo workspace.

[**Water**][Water] 💧 sits alongside [**Rest**][Rest] ⛱️ (the bundler and server
build pipeline), [**Common**][Common] 🧑🏻‍🏭 (the shared abstract foundation and
`ProviderType` definitions), [**Cocoon**][Cocoon] 🦋 (the extension host),
[**Sky**][Sky] 🌌 (the workbench UI), [**Vine**][Vine] 🌿 (the gRPC protocol
definitions and transport), [**Wind**][Wind] 🍃 (the Electron→Tauri
compatibility layer and route manifest owner) and [**Air**][Air] 🪁 (the
background daemon).

### Integration 🔗

| Consumer                    | How [Water][Water] 💧 Was Used (historical)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| --------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| [**Mountain**][Mountain] ⛰️ | Compiles the Maintain-owned `Element/Mountain/Configuration/Generated/Surface/` behind `Surface_Generated` (403 rows: 28 `Native` / 375 `Passthrough`; 5 `.rs` files: `Contract.rs`, `Surfaces.rs`, `RPC.rs`, `Module.rs`, `ILanguageFeaturesService.rs`) and `Element/Mountain/Configuration/Override/Surface/Surfaces.rs` behind `Surface_Override` (195 rows: 108 `Discard` / 46 `Native` / 41 `Relay`); runtime lookup prefers the override table. Water Emit's historical 402-row / 409 `.rs` tree across 410 files is retired. |
| [**Rest**][Rest] ⛱️         | Historically compiled by `Compile::Probe!` as a library at build time (the proc macro moved to `Element/Maintain/Compile` as `Compile::Template!`); builds or reuses the server for the live harness.                                                                                                                                                                                                                                                                                                                                |
| [**Common**][Common] 🧑🏻‍🏭     | Historically supplied `ProviderType::Enum` and the shared schema types the retired surface map was derived from.                                                                                                                                                                                                                                                                                                                                                                                                                     |
| [**Cocoon**][Cocoon] 🦋     | The extension host under test; historically received the synthetic `water-probe` extension during the live run and compiles the Maintain-owned `Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts` table (Water Emit no longer wrote a Cocoon generated tree before retirement).                                                                                                                                                                                                                                        |
| [**Sky**][Sky] 🌌           | The workbench whose `vscode` API was wrapped by the probe and fuzzed by the extension; consumes `@codeeditorland/wind`.                                                                                                                                                                                                                                                                                                                                                                                                              |
| [**Vine**][Vine] 🌿         | Compiles the Maintain Codegen Protocol-owned `Element/Vine/Configuration/Generated/` RPC/proto tree; the gRPC contract is loopback-only, token-authenticated and optionally TLS-wrapped.                                                                                                                                                                                                                                                                                                                                             |
| [**Wind**][Wind] 🍃         | Owns its route manifest at `Element/Wind/Source/Configuration/Route.ts` and `Element/Wind/Source/Configuration/RouteCatalog.ts`.                                                                                                                                                                                                                                                                                                                                                                                                     |
| [**SideCar**][SideCar] 🚃   | The Node binary the patched Node is provisioned into; `Node` returns `<Prefix>/bin/node`.                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| [**Air**][Air] 🪁           | The background daemon that shares the workspace crate conventions and token helpers.                                                                                                                                                                                                                                                                                                                                                                                                                                                 |

### Naming Authority 🧭

`VS Code` is the only naming authority:

- `surface` = `VSCodeAPI/<namespace>/<method>` or `ExtHostRPC/<Shape>/$method`
- `tile` = `Mountain/<surface>`
- generated file (historical) =
  `Element/Mountain/Configuration/Generated/Surface/<surface>.rs`; per-surface
  tile modules are retired and the checked-in tree now carries the fixed
  `Contract.rs`, `Surfaces.rs`, `RPC.rs`, `Module.rs` and
  `ILanguageFeaturesService.rs` files.

The map is schema-derived only and carries no [Mountain][Mountain] ⛰️ file
paths. Generated and FeatureSurface artifacts are owned by Maintain Codegen
Surface/Protocol/LanguageFeatureSurface and compiled by [Mountain][Mountain] ⛰️
(`Element/Mountain/Configuration/Generated/Surface/`, overlaid from
`Element/Mountain/Configuration/Override/Surface/Surfaces.rs`). Historically
[Water][Water] 💧 kept its data map (`Target/Map/Mountain.json`) and `Target/`
outputs, including the shared identity table `Target/SurfaceTable.{json,rs,ts}`;
`Target/` is deleted. Historically `SurfaceTree::Elements::Fn()` returned an
empty list, so [Water][Water] 💧 wrote no shared TypeScript surface tree;
[Wind][Wind] 🍃 reads its route manifest at
`Element/Wind/Source/Configuration/Route.ts` and
`Element/Wind/Source/Configuration/RouteCatalog.ts`, and [Sky][Sky] 🌌 resolves
[Wind][Wind] 🍃's route catalog through its `@codeeditorland/wind` dependency.

### The Rest Rule 📏

Every `.ts`/`.js` that is included, parsed, read, ingested or run from Rust must
be compiled by [**Rest**][Rest] ⛱️ and live beside the `.rs` file that uses it
(e.g. `Addon/Probe.ts`, `Script/Attach/Attach.ts`, `Script/Drain/Drain.ts`,
`Script/Call/Call.ts`, `Script/Switch/Switch.ts`) - even the smallest string or
expression parsed/evaluated. No JavaScript expression is built in Rust:
parameters are passed as data (CDP `Runtime.callFunctionOn` arguments) and the
code is compiled TypeScript.

---

## Getting Started 🚀

> [!NOTE] **Research archive.** `Element/Water` is excluded from the root Cargo
> workspace after the 2026-12-29 retirement. The prerequisites, build and test
> commands below are retained as the historical research reference; they are not
> part of the Land build.

### Prerequisites 📦

- **Rust** 1.85.0 or later (edition 2024; the workspace pins a nightly toolchain
  with `rustfmt`, `clippy` and `rust-src`)
- **Node.js** and **pnpm** for `Environment`, `Harness` and the addon build
- The vendored `VS Code` checkout at `Dependency/Microsoft/Dependency/Editor` in
  Land for the schema, surface, policy and live paths
- A Node checkout for `Node` patch/build (patch lives in
  `Node/Patch/Node.patch`)

### Build 📦

```bash
cd Element/Water
cargo build -p Water
cargo build -p Addon   # builds probe.node
```

### Test 🧪

```bash
# Run the Water assembly tests
cargo test -p Water

# Run the crate suites
cargo test -p Core
cargo test -p Coverage
cargo test -p Flow
cargo test -p Policy
cargo test -p Reverse
cargo test -p Parity
cargo test -p Emit
cargo test -p Map
cargo test -p Surface
cargo test -p Schema
cargo test -p Harness
cargo test -p Node
cargo test -p Events
cargo test -p Extension
cargo test -p Script

# Run with logging
RUST_LOG=debug cargo test
```

### CLI 📟

> [!NOTE] **Historical CLI reference.** The `Water` binary source survives in
> the research archive, which is excluded from the Cargo workspace; the commands
> below are historical and not part of the Land build. `Emit`, `Surface`, `Flow`
> and `Harness` generation paths are retired; the CLI historically refused
> `Emit` without `--Check` before dispatch.

Historically, the binary ran from the [Water][Water] 💧 Element root with
`cargo run -p Water -- <Verb>`. Flags were spelled with their long names; the
parser owns the command surface (`Configuration/Source/CLI/Verb.rs`).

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
| `Surface`      | `cargo run -p Water -- Surface --Common <CommonRoot> --Mountain <MountainRoot> --WaterDir <dir>`            |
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

The miniature demo is the shortest end-to-end check (historical):

```sh
cargo run -p Water -- Demo
```

### As a Library 📦

The library surface is retained in the research archive; these snippets are
historical and the archive is not built by the workspace.

```rust
use LibraryWater::{Example, Splash};

// Run the miniature demo fabric in a directory
let Report = Example::Fn(std::path::Path::new("Target/WaterDemo"))?;

println!("tiles={} gap={} digest={}", Report.Tile, Report.Gap, Report.Digest);
```

```rust
use LibraryWater::Splash;

// One full loop pass over a Fabric and drained events
let Report = Splash::Run::Fn(&Fabric, &Repository, &Events)?;

println!("promoted={} receipts={}", Report.Active, Report.Receipt);
```

### Key Dependencies 🧩

| Crate                                     | Purpose                                                                                               |
| ----------------------------------------- | ----------------------------------------------------------------------------------------------------- |
| `clap`                                    | CLI parsing for the [`Water`][Water] 💧 binary                                                        |
| `serde`, `serde_json`                     | Canonical JSON rows, parameters and reports                                                           |
| `sha2`                                    | Content digests and repository seals                                                                  |
| `redb`                                    | Durable store for tiles and the event ledger                                                          |
| `git2`                                    | Node patch apply and checkout reset without shell `git`                                               |
| `tokio`                                   | Async runtime for Shock, Harness and the CLI                                                          |
| `quote`, `proc-macro2`                    | Emitting Rust source for the historical generated tree                                                |
| `napi` / `napi-build`                     | The `probe.node` addon                                                                                |
| [`Rest`][Rest] ⛱️                         | Historical compile-time TypeScript compilation (`Compile::Probe!`; now Maintain `Compile::Template!`) |
| `tsrs`                                    | In-process type-checking                                                                              |
| `oxc_*`                                   | AST parsing for `Schema` and `Policy`                                                                 |
| `bbtree`                                  | Ordered event tables in `Events::Ledger::Durable`                                                     |
| `syn`, `prettyplease`                     | Historical Rust source rendering/reading in `Hosted::Code` and the deleted `Emit`                     |
| `Hosted`, `Lexical`, `Spatial`, `Tabular` | Workspace substrates for JSON, token helpers, paths and tables                                        |
| [`Common`][Common] 🧑🏻‍🏭                     | Shared workspace types (workspace-internal crate)                                                     |

---

## Compatibility 🔌

Historically, [Water][Water] 💧 was designed to be compatible with:

| Target                      | Integration                                                                                                                                                                                                                                                                                                                                                                                                                     |
| --------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [**Mountain**][Mountain] ⛰️ | Compiles the Maintain-owned `Element/Mountain/Configuration/Generated/Surface/` behind `Surface_Generated` (403 rows: 28 `Native` / 375 `Passthrough`; 5 `.rs` files) and `Element/Mountain/Configuration/Override/Surface/Surfaces.rs` behind `Surface_Override` (195 rows: 108 `Discard` / 46 `Native` / 41 `Relay`); runtime lookup prefers the override table. Water Emit's historical 402-row / 409 `.rs` tree is retired. |
| [**Rest**][Rest] ⛱️         | Historically compiled as a library by `Compile::Probe!` (the proc macro moved to `Element/Maintain/Compile` as `Compile::Template!`); builds or reuses the server in the live harness.                                                                                                                                                                                                                                          |
| [**Common**][Common] 🧑🏻‍🏭     | Historically supplied `ProviderType::Enum` and shared schema types for the retired FeatureSurface map.                                                                                                                                                                                                                                                                                                                          |
| [**Cocoon**][Cocoon] 🦋     | Extension host under test; historically hosted the synthetic `water-probe` extension and compiles the Maintain-owned `Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts` table (Water Emit no longer wrote a Cocoon generated tree before retirement).                                                                                                                                                             |
| [**Sky**][Sky] 🌌           | Workbench whose `vscode` API was wrapped by the probe; consumes `@codeeditorland/wind`.                                                                                                                                                                                                                                                                                                                                         |
| [**Vine**][Vine] 🌿         | Compiles the Maintain Codegen Protocol-owned `Element/Vine/Configuration/Generated/` RPC/proto tree.                                                                                                                                                                                                                                                                                                                            |
| [**Wind**][Wind] 🍃         | Owns its route manifest at `Element/Wind/Source/Configuration/Route.ts` and `Element/Wind/Source/Configuration/RouteCatalog.ts`.                                                                                                                                                                                                                                                                                                |
| [**SideCar**][SideCar] 🚃   | Receives the patched Node binary from `Node`.                                                                                                                                                                                                                                                                                                                                                                                   |
| [**Air**][Air] 🪁           | Shares workspace crate conventions and substrate dependencies.                                                                                                                                                                                                                                                                                                                                                                  |

---

## API Reference 📖

- **[Rust API Documentation](https://rust.documentation.water.editor.land/)** 📖
- [Water Documentation](Documentation/GitHub/README.md) - historical shape,
  source map, boundaries and commands
- [Water Architecture](Documentation/GitHub/Architecture.md) - model,
  forward/reverse/reconcile pipelines, generated trees and ownership gates
- [Water Deep Dive](Documentation/GitHub/DeepDive.md) - module-by-module
  contracts, data shapes, state machines, limits and gates
- `Emit` (retired) - the historical generated contract, row table and override
  overlay; the Emit crate is deleted
- [Harness](https://github.com/CodeEditorLand/Water/tree/Current/Harness/README.md) -
  live server pipeline and cleanup guarantee
- [Node](https://github.com/CodeEditorLand/Water/tree/Current/Node/README.md) -
  the Node patch, build and provision story

---

## Related Documentation 📖

- [Land Documentation](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/README.md) -
  complete documentation index
- [CHANGELOG](https://github.com/CodeEditorLand/Water/tree/Current/CHANGELOG.md) -
  version history
- [**Rest**][Rest] ⛱️ - bundler and server build pipeline -
  [GitHub](https://github.com/CodeEditorLand/Rest)
- [**Common**][Common] 🧑🏻‍🏭 - shared abstract foundation -
  [GitHub](https://github.com/CodeEditorLand/Common)
- [**Mountain**][Mountain] ⛰️ - main application process -
  [GitHub](https://github.com/CodeEditorLand/Mountain)
- [**Cocoon**][Cocoon] 🦋 - extension host -
  [GitHub](https://github.com/CodeEditorLand/Cocoon)
- [**Sky**][Sky] 🌌 - workbench UI layer -
  [GitHub](https://github.com/CodeEditorLand/Sky)
- [**Vine**][Vine] 🌿 - gRPC protocol definitions and transport -
  [GitHub](https://github.com/CodeEditorLand/Vine)
- [**Wind**][Wind] 🍃 - Electron→Tauri compatibility layer and route manifest
  owner - [GitHub](https://github.com/CodeEditorLand/Wind)
- [**SideCar**][SideCar] 🚃 - prebuilt Node sidecar -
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

[**Land**][Land] 🏞️ is proud to be an open-source endeavor. Our journey is
significantly supported by the organizations and projects that believe in the
future of open-source software.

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
