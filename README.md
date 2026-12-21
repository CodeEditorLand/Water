# **Water**

**Plane / Owner** - Water/Route plane, owner `Water`: owns `Coverage.json`,
`Policy.json`, `Unobservable.json`, `RouteState.json`, `Replay.json`,
`Parity.json` and the `Keys` research crate; may read parsed ledgers and
observations; never writes Mountain `Source/**` or a local classification.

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
  the schema surfaces to tiles, and emit Mountain's `Configuration/Generated/`
  tree.
- **Reverse** - attach a probe addon to a live `VS Code` server, record every
  surface call in Rust memory, drain the events, normalize them against the
  schema, and classify replay parity.
- **Reconcile** - compute the declared / emitted / observed / gap ledger and run
  the whole pipeline to a digest-stable fixpoint.

The architecture chain is
`Fabric → Weave → Strand → Seep → Tile → Layer → Water → Splash`. The core model
is the `Fabric`: `Port` rows (a `Surface`, `Boundary`, `Host` or `Capability`)
joined by directed `Wire` rows and selected into a legal `Weave`. A `Wafer` is
the working row while developing; a `Tile` is the durable row written to the
repository (`Water.redb` plus `Tile/<Route>/<slug>.json`). A `Seep` validates
one crossing of a wire, a `Layer` wraps a tile in an onion chain, `Water` is the
repository, and `Splash` is the process that diffs the gap, promotes tiles and
runs one full loop pass. `Core::Input` owns the shared readers (`Schema`,
`Dictionary`, `Events`, `Rows`), `Core::Surface` owns exact surface identity,
and `Core::Surface::Table` writes the shared Rust/TypeScript/JSON identity table
(`Target/SurfaceTable.*`). Water owns the `FeatureSurface` map and emits
Mountain's `Configuration/Generated/` tree; for the TypeScript surface tables
(`SurfaceTable.ts` / `Module.ts`) Wind was the sole owner, but Wind `056bbbc4`
deleted `Wind/Configuration/Generated`; the 6 Wind tables are dead output
pending Water Emit dropping the Wind target. Wind reads
`Source/Configuration/{Route,RouteCatalog}.ts`, and Sky resolves Wind's route
catalog through its `@codeeditorland/wind` dependency instead of keeping a local
copy.

**Water is engineered to:**

1. **Model the Fabric** - Declare ports, wires, weaves, seeps and layers so
   transport legality and technology selection are checked by rules, not by
   convention (`Fabric`, `Seep`, `Layer`).
2. **Generate Mountain's Tree** - Turn the `VS Code` schema and the Mountain
   name map into `Configuration/Generated/` (`Surfaces.rs` with the `NATIVE`
   handler table, `Contract.rs`, `Module.rs`, `Matrix.rs`) and the
   `Override/Water` overlay (`Map`, `Surface`, `Emit`).
3. **Probe a Live Server** - Load a napi-rs addon into a running `VS Code`
   server, wrap `vscode`, Node builtins, `RPCProtocol` and `child_process`, and
   keep the events in Rust memory (`Addon`, `Events`, `Shock`).
4. **Reconcile the Ledger** - Compute `Coverage.json`, `Reverse.json` and
   `Parity.json` from the schema, the map and the observed events (`Coverage`,
   `Reverse`, `Parity`, `Policy`).
5. **Close the Loop** - Run schema → `Core::Surface::Table` → surface → map →
   emit → coverage → reverse → parity (plus an optional live harness pass) until
   the digest repeats (`Flow`, `Selfcheck`), recording file-backed revisions
   (`Flow::Revision`) and generating `Target/Docs/GOALS.md` (`Flow::Docs`).

---

## Key Features 💧

**Fabric Legality** - `Fabric::Legal` decides whether a transport may cross a
wire, `Fabric::Enumerate` validates a technology selection into a legal weave,
and `Fabric::Strand` enumerates every legal path between two ports. Unknown
technologies and illegal wires are refused, never guessed.

**Durable Repository** - Water is a repository: tiles, layers, events, profiles,
receipts and decisions live as files whose path is their identity, with
`Water.redb` tables (`Tile`, `Receipt`) and `Tile/<Route>/*.json` projections.
Canonical JSON is sealed by SHA-256; `Repository::Merge` owns the CRDT rule
(none → write, same digest → no-op, different digest → `Digest_Conflict`).

**Layer Chain** - Six layer kinds (`Middleware`, `Guard`, `Override`, `Retire`,
`Rollback`, `Relay`) ordered by precedence tens (10, 20, 30). `Layer::Chain`
orders the chain and refuses precedence collisions; the chain runs as an onion
around the provider.

**Splash Loop** - `Splash::Diff` computes the gap (declared - observed - tested

- implemented), `Splash::Promote` moves a tile to `Active` with a receipt, and
  `Splash::Run` is one full pass: fold profiles, observe tiles, promote
  mechanical rows, validate layers, write the repository, report.

**Name Map and FeatureSurface** - `Map` derives one exact row per
`Dictionary.json` surface (`Map/Mountain.json`, 403 exact rows; no fuzzy
matching); `Surface` derives the language-feature table 1:1 from
`ProviderType::Enum` and the parsed `VS Code` schema. `Core::Surface` is the
single identity owner (`Declared`, `Callable`, `Fields`, `API`, `Dictionary`,
`Aliases`, `Union`, `Normalize`, `Gate`, `Metadata`) and `Core::Surface::Table`
writes `Target/SurfaceTable.{json,rs,ts}` with identical rows for Rust and
TypeScript. Artifact names come from the parsed schema interface, never
hand-typed.

**Generated Tree** - `Emit` writes Mountain's `Configuration/Generated/` tree
using `quote`/`proc-macro2` (never `format!` Rust source): `Surfaces.rs` (sorted
`Row` table plus the `NATIVE` handler table from `Shortcuts.json`),
`Contract.rs` (the generic `Surface` trait + `Registry`), thin `<Surface>.rs`
modules, `Module.rs` (header from the documented `Emit/Source/Module.md`
Contract/Limits comment block) and `Matrix.rs`. `Override/Water/**` is overlaid
on `Configuration/Override/` (`Overrides.rs` parsed with `syn`, winning by
`Surface`); `.Water_Emit.json` cleans stale files. Every emitted surface is
gated against `Dictionary.json` before anything is written.
`Emit/Source/Module.md` is a fenced comment block stripped by
`Hosted::Markdown::Fence_Body`, and the checked-in
`Element/Mountain/Configuration/Generated/` is the full emitted tree (402
`ProductTile` rows in `Surfaces.rs`, 0 candidate rows, 408 `.rs` files across
410 files, documented `Module.rs` header). Regenerate through `Emit` rather than
hand-editing either file. `Emit/Source/SurfaceTree.rs` (`Write_Element`) writes
the shared per-Element TS surface tree
(`Configuration/Generated/{SurfaceTable.ts,Module.ts}`, 594 rows,
`SurfaceID`/`FindSurface` registry). **Ownership direction:** Wind is the sole
owner of this generated tree; Sky no longer carries a local
`Configuration/Generated/` copy and resolves `SurfaceTable.ts`/`Module.ts`
through its `@codeeditorland/wind` dependency. `SurfaceTree::Elements()` is the
sorted Element list, `Emit/Source/Wind.rs` is a thin delegate, and `Emit::Fn`
loops the Elements and skips absent directories. Each Element carries an
authored `Configuration/Override/Module.ts` scaffold (`FindOverride`,
`ResolveSurface`) and a `GeneratedSurface` test; generated and override trees
are tracked, while `Source/Configuration/` stays ignored. Evidence:
`cargo test -p Emit` 28/28; Wind `pnpm test` 2 files / 7 tests and
`pnpm type-check` pass; Cocoon `pnpm test` 1 file / 2 tests; Common `pnpm test`
5 files / 50 tests and `pnpm type-check` pass; Worker `pnpm test` 2 files / 4
tests and `pnpm type-check` pass. Skipped Elements: the retired `Output` Element
has no directory; `Echo` has 0 TS files (tsconfig and package only);
`Air`/`Mist` are Rust-only (0 TS files, no package); `Rest` has no
`tsconfig.json`.

**Mountain Parity Receipt** - `ProviderLookup` resolves `ProviderType` through
`Generated::ILanguageFeaturesService`, `Generated::Matrix::TILE` and
`Generated::Index::Contract::Registry`, preferring `Override::Surfaces` under
`Water_Override`;
`cargo test -p Mountain --test ProviderLookup --features Water_Generated` passes
5/5 (`GeneratedTableMatchesMapAndDictionary`, `ParityReceiptCounts`,
`OverrideAndNativeResolution`,
`SchemaSymbolsResolveThroughGeneratedTableAndOverrides`,
`MountainParityReceiptIsWrittenAndDeterministic`) and writes
`receipts/Mountain.json` (`status: verified`).
`cargo check -p Mountain --features Water_Generated` passes with
`Error::Common as Error_Common`; full link
`cargo build -p Mountain --features Water_Generated` passes (exit 0, 4m12s,
2026-12-20 14:16-14:20, binary `Land/Target/debug/Mountain` 167,289,088 bytes;
warnings only third-party Tao/Wry, Vine `ring` deprecation and the build-script
note that Store plan `Editor` was absent from `Knowledge.redb` so
`EditorModel.rs` is reused); full link
`cargo build -p Mountain --features Water_Override` also passes (exit 0, 4m54s
incl. build-lock wait, 14:21:50-14:26:45, binary 167,282,608 bytes, same warning
set).

**Mountain RPC Route Gate** - `Element/Mountain/Test/RPC_Route_Gate.rs`
(`cargo test -p Mountain --features Water_Generated --test RPC_Route_Gate --offline`,
7/7 pass) gates the generated RPC dispatch: 565/565 dispatch rows resolved, 3/3
expected gap shapes explicit, 374 `Passthrough` rows unclassified until the
Water route partition classifies them, and `Silent == 0`; `Gate::Check` refuses
unresolved dispatch, missing gap shapes, unclassified `Passthrough` or silent
nulls.

**Probe Addon** - `Addon` is a napi-rs `cdylib` (`probe.node`) that compiles
`Probe.ts` with `Compile::Probe!` at build time, supplies parameters and owns
the event store (`globalThis.__WaterNative.record` / `.drain` / `.arm` /
`.armed` / `.open` / `.flush` plus the libuv exports `uv_handles` /
`uv_snapshot`). Events live in Rust memory (`Events::Store`, ring-bounded by
`WATER_MAX_EVENTS`) and can be persisted to a durable journal
(`Events::Durable::Store`, bbtree tables over an append-only journal) with a
live socket line protocol (`WATER_EVENTS_SOCK`, `Events::Live`). With
`WATER_HOOKS=libuv` and `WATER_ARMED=1`, `Probe.ts` wraps the Node native
bindings (`fs`, `spawn_sync`, `process_wrap`, `pipe_wrap`, `tcp_wrap`) and
records one bounded handle snapshot through `uv_snapshot`; live probe on the
custom Node v28.0.0-pre produced 31 rows (Libuv 18 / Node 13), all
`Error:false`, including `Libuv/fs/open`, `Libuv/fs/internalModuleStat`,
`Libuv/fs/lstat` (6), `Libuv/fs/readFileUtf8` (2), `Libuv/fs/mkdtemp`,
`Libuv/fs/writeFileUtf8`, `Libuv/fs/stat`, `Libuv/spawn_sync/spawn`,
`Libuv/process_wrap/Process/spawn`, `Libuv/tcp_wrap/TCP/connect`,
`Libuv/fs/unlink`, `Libuv/fs/rmdir` and `Libuv/handles`
(`Args async=4,check=2,idle=1,pipe=1,prepare=1,timer=1`, `Result alive=0`);
`uv_handles()` returned 12 handles. `cargo test -p Addon` 7/7 passes.

**Shock Reverse Probe** - `Shock` is Splash reversed: an external client
resolves `webSocketDebuggerUrl` from `/json/list`, connects the inspector
WebSocket, loads the addon in the target (`createRequire`), and drains events
through `Runtime.evaluate`. One file per concept (`Resolve`, `Parse`, `Connect`,
`SendText`, `SendPong`, `ReadText`, `Request`, `Evaluate`, `Call`, `Attach`,
`Drain`, `Multi`, `MultiDrain`, `Switch`, `Failure`).

**Two Kinds of Parity** - The single source for the route partition, the hard
gate and the separation of parities is
`.notes/standard/Water-Route/STANDARD.md`. Structural / coverage / identity
parity is the `Coverage.json` route partition:
`declared = observed union policySkipped union unobservable union control union gap`,
with `gap == 0`, `policyMissing == 0` and `unmatched == 0` enforced by
`Coverage::Check` (`Water Route --WaterDir <dir>` and the `Selfcheck` `route`
check). `route/policyMissing` is every route-declared surface absent from
`Policy.json` `surfaces[].Surface`, excluding `control` and `policySkipped`.
Behavioural parity is separate: the same call and arguments produce the same
result, error, chain and state as the pinned VS Code service, which needs an
independent reference (pinned VS Code) and candidate (emitted Rust or live
consumer); receipts that cannot name their reference and candidate cannot claim
parity. `Replay.json`, `Parity.json`, `Shortcuts.json`, `Differential` and
`Oracle` are recorded/behavioural evidence, not the structural partition.
Current route partition: declared 404, observed 402, policySkipped 1
(`VSCodeAPI/env/openExternal`), unobservable 1
(`ExtHostRPC/ExtHostChatAgentsShape2`), control 1 (`CDP/switch`), gap 0,
unmatched 0, policyMissing 0 (`Target/Policy.json` 550 surfaces = 370
`VSCodeAPI` + 173 `ExtHostRPC` + 7 `Node`). `MainThreadChatAgentsShape2` is
observed through real `ExtHostRPC/MainThreadChatAgents2/$registerAgent`; the
route gate passes. Behaviourally proven surfaces remain 0. Full comparison:
`.notes/plan/Splash-Water/Parity-Comparison.md`.

**Coverage Ledger** - `Coverage` writes `Coverage.json` with sorted,
deduplicated legacy sets (`declared` / `emitted` / `observed` / `gap` plus
`dictionaryDeclared`, `dictionaryObserved`, `schemaDeclared`, `schemaObserved`,
`unmatched`, `policySkipped`, `unobservable`, `control`) and the `route`
partition (`declared`, `observed`, `policySkipped`, `unobservable`, `control`,
`gap`, `unmatched`, `policyMissing`, `counts`). Every route candidate appears
exactly once; `Coverage::Check` is the hard gate (`route/gap == 0`,
`route/policyMissing == 0`, `unmatched == 0`), exposed as
`Water Route --WaterDir <dir>` and the `Selfcheck` `route` check. Current
receipt: legacy declared 471, emitted 836, observed 402, gap 4, policySkipped 1,
control 1, unmatched 0; route declared 404 = observed 402 + policySkipped 1 +
unobservable 1 + gap 0, control 1 (`CDP/switch`), route gap 0, unmatched 0,
policyMissing 0 (550 Policy surfaces: 370 `VSCodeAPI` + 173 `ExtHostRPC` + 7
`Node`). The gate passes (`Water Route --WaterDir Target`). Standard:
`.notes/standard/Water-Route/STANDARD.md`. Every set is a `BTreeSet`, so the
output is deterministic.

**RouteState Ledger** - `Flow::RouteState` (`Flow/Source/RouteState.rs`) reads
the `Coverage.json` route partition, `Policy.json` surfaces, optional
`Unobservable.json` witnesses, optional `Corroboration.json` rows
(`{Surface, Sources, Independent, Agree, Witness}`) and any existing
`RouteState.json` (`promotions`, `demotions`, promoted `ProductTile` rows) and
writes deterministic `Target/RouteState.json` schema `RouteState/0.1.0` with
`basis`, `inputs`, `counts`, `states`, `surfaces`, `classifications`,
`corroboration`, `witnesses`, `policyMissing`, `unmatched`, `promotions` and
`demotions`. Route-observed rows with `Independent:true`, `Agree:true` and
non-empty `Sources` become `Corroborated`; observed rows with `Agree:false`
become `Gap` with classification `Disagreement` and the corroboration `Witness`;
observed rows with `Independent:false` stay `Observed`; classified rows stay
`Classified`; malformed rows (empty `Surface`/`Sources`/`Witness`, non-boolean
`Independent`/`Agree`, duplicate `Surface`) are refused. `RouteState::Fn`
preserves an existing promoted `ProductTile` row only while the surface is still
corroborated (`Independent && Agree`, route observed and not in route `gap`) and
the existing row carries `Corroborated:true`, `Gate:true`, `Product:true` and a
non-`DriverCandidate` `From`; existing `promotions`/`demotions` carry forward,
and a lost-corroboration rebuild is refused as `ProductTile_Corroboration_Lost`
without rewriting the ledger. `RouteState::Check` validates row/state/count
consistency, corroboration evidence/counts and the product boundary; `Promote`
refuses `DriverCandidate -> ProductTile` and requires corroboration plus gate;
`Demote` returns stale rows to `Gap`; `Emits_Product` is true only for
`ProductTile`; no unpromoted row is promoted automatically.
`Target/RouteState.json` was regenerated via
`Water RouteState --WaterDir Target` after promotion and keeps
`ProductTile 402`; counts: total 551 / DriverCandidate 146 / Observed 0 /
Classified 3 / Corroborated 0 / ProductTile 402 / Gap 0; input counts
`policyRows` 550, `routeDeclared` 404, `routeObserved` 402, `routePolicySkipped`
1 (`VSCodeAPI/env/openExternal`, policySkipped/not observed),
`routeUnobservable` 1 (`ExtHostRPC/ExtHostChatAgentsShape2`), `routeControl` 1,
`routeGap` 0, `routeUnmatched` 0, `routePolicyMissing` 0, `unobservableRows` 1;
corroboration counts `corroborationRows` 402, `corroborationCorroborated` 0,
`corroborationDisagreements` 0, `corroborationDisagreementGaps` 0,
`corroborationNotIndependent` 0; `promotions` 402 (every promoted row
`From: "Corroborated"`, `Gate: true`, `Product: true`,
`Corroboration: {Independent: true, Agree: true}`); `demotions` empty.
`Target/Corroboration.json` has 402 rows with
`Sources: ["Harness/Events.json", "Policy.json"]`. Rebuild and check the ledger
with `Water RouteState --WaterDir Target`. `Emit::Gate::Require` reads the
ledger before any write and refuses non-product rows (`RouteState_Missing` /
`RouteState_Invalid:<reason>` / `Emit refused: Non_Product_Surface: ...`); the
real `Target` now has 402 `ProductTile` rows so the gate accepts promoted
surfaces (product `Generated` tree not regenerated; `SurfaceTree::Elements()` is
still `["Wind"]`). `RouteState::Check` detail:
`routeState total 551 DriverCandidate 146 Observed 0 Classified 3 Corroborated 0 ProductTile 402 Gap 0`.
Tests: `cargo test -p Flow --offline --test RouteState` 21/21 pass (13
existing + 6 corroboration + 2 promotion-preservation tests);
`cargo test -p Flow -p Water --offline` 68 passed / 0 failed (Flow 45:
Corroboration 6, Flow 12, Promotion 6, RouteState 21; Water 23: Assembly 13, CLI
10); the `RouteState` CLI verb parse test passes. Mountain `Boundary` 4/4 pass
with `Generated` 402 / candidate 0 / `ProductTiles` 402 / `Unpromoted` 0 /
`Uncorroborated product tiles` 0; `Passed` is true.

**Reverse Normalization** - `Reverse` normalizes every observed port 1:1 against
schema declared names first and dictionary-only surfaces second, writes
`Reverse.json` and Mountain-side stub artifacts, and classifies each surface as
`observed`, `emitted`, `declared_only` or `unmatched`. Current receipt: declared
436, observed 401, emitted 403, artifacts 70, declared_only 33, dictionary_only
368, unmatched 228 raw (canonical Flow projection 1), aliases 35.

**Parity Classification** - `Parity` replays the recorded harness events against
the declared surface set, writes `Parity.json`, writes the recorded replay
separately as `Replay.json`, writes a deterministic receipt under
`receipts/Parity.json`, and separates aliases and interface fields from the
callable declared set. `Parity.json` and the receipt carry comparison metadata
from `Hosted::Comparison::Pair` (`reference` `pinned VS Code`, `candidate`
`emitted Rust`, `independent: false`, `feasible: false`, `proven: false`,
`status: Not_Proven`) and no `replay` block. Current receipt: declared 404,
observed 401, unexercised 3, match 108, mismatch 0, expected 293, aliases 35,
fields 32; `Replay.json` (`basis` `recorded_samples_vs_generated_native_table`)
args 139 / match 28 / mismatch 111 / skipped 329 (295 error rows + 34 empty
Args), expected 111; 111 diffs, class `Provider_Passthrough` 111 across 79
surfaces (no `Native`/`Relay`/`Discard` mismatches). Here `match 108` /
`expected 293` / `mismatch 0` is recorded-event ledger consistency (no
contradictory rows, no unexpected probe failure), not parity with VS Code; the
replay is a round-trip through the generated `NATIVE` table built from the same
recorded samples, so `independent` and `feasible` stay `false` and the pair is
`Not_Proven`. SHA-256: `Parity.json` `08d90262...`, `Replay.json` `46e33a5c...`,
`receipts/Parity.json` `f577ca25...`. `Parity::Shortcuts` proposes
recorded-deterministic `Provider: Native` shortcuts (`Shortcuts.json`): 28
proposed / 28 entries (25 `pure`, 3 `grammar`), and `Emit` promotes those rows
into `Surfaces::NATIVE`.

**Differential Fuzz Receipt** - `Parity::Differential`
(`Parity/Source/Parity/Differential.rs`) replays a deterministic seeded sample
of recorded calls against the recorded upstream outcome and the generated tile
dispatch model, diffs results, errors and chains, and writes
`receipts/Differential.json` (462,238 bytes). Fixed seeds `[459, 7, 20261220]`,
primary 459, sample 96 per seed; sorted `cases` records carry `ArgsDigest`,
`UpstreamDigest`, `TileDigest`, `Kinds`, `Match`, `Digest`, `Seed` and
`Surface`, plus per-seed SHA-256 digests and `digests.cases`
`756407fd080f08b7cadf442e3cf64858de492ed494b3285b68c2093828d66c6b` via
`Hosted::Digest::Bytes_Fn`. Current receipt: calls 288, cases 288, events 1118,
match 7, mismatch 281, diffs 604 (result 260, error 190, chain 154), expected
70, seeds 3; mismatch classes `Missing_Surface` 438, `Expected_Failure` 70,
`Provider_Passthrough` 88, `Chain_Stack_Head` 8 (no `Provider_Relay`,
`Provider_Discard`, `Native_Mismatch` or `Provider_Unknown`); input digests
Events `5f3c2a9c...`, Parity `08d90262...`, Policy `c42afd29...`, surfaces
`66a9ce07...`; parity 404/401/3/108/0/293; policy 550 surfaces in that receipt.
Explicit gap (`gap.feasible: false`): upstream is recorded `Harness/Events.json`
rows (no live VS Code upstream replay), tiles are the generated `Surfaces.rs`
dispatch model (not a call into the emitted Rust crate), and chains compare
recorded stack head and generated tile route only (nested frames not replayed);
live upstream-vs-tiles differential remains open. Tests
`Differential_Receipt_Records_Seeds_Digests_And_Counts` and
`Differential_Samples_Bounded_Seeded_Cases_And_Classifies_Diffs`;
`cargo test -p Parity --no-fail-fast` 32/32 passes (32 passed, 0 failed; 25
Parity + 7 Oracle).

**Test-Suite Oracle Receipt** - `Parity::Oracle`
(`Parity/Source/Parity/Oracle.rs`) scans the vendored `VS Code` tree's
`src/vs/workbench/api/test/**` through `Policy::Scenario`, `Policy::Corroborate`
and `Policy::Test_Source`, digests every test source file with
`Hosted::Digest::Bytes_Fn`, summarizes `<WaterDir>/diagnostics.json` through
`Typecheck::Summary` and the optional `<WaterDir>/OracleExecution.json` bounded
run through `Execution_Summary`, and writes byte-identical `Oracle.json` and
`receipts/Oracle.json` (477,798 bytes, SHA-256
`a94ca4b582487b8a895912b0265d3b65f917f69733d966cf571f8cff7482610f`). Current
receipt: scenarios 1402, suites 176, tests 1226, skipped 0, only 0, files 120
(3,216,910 bytes), corroboration 22 (15 Interactive, 4 Mock, 3 Skip),
diagnostics absent (0 rows, `diagnosticsPresent` 0, `diagnosticsRows` 0);
bounded execution `status: bounded`, runner `mocha 12.0.3 / Node v24.22.3`,
executed 21 files / 43 suites / 234 tests (233 passed, 0 failed, 1 skipped;
`casesTotal` 234, `truncated` true, 64 sorted case rows); digests diagnostics
null, policy `14848c27...`, events `5f3c2a9c...`, parity `ac350af6...`,
execution `2f2f0577...` (SHA-256 of `OracleExecution.json`). The `policy` object
encodes the bounded Oracle policy: `mode: bounded-mocha-subset`,
`supported: true`, `subset.scope: src/vs/workbench/api/test/common/**`,
`subset.execution: OracleExecution.json`, and `fullSuite.supported: false` with
the Editor harness command
(`pnpm install && pnpm run compile && pnpm run electron && ./scripts/test.sh`),
prerequisites (`node_modules`, compiled output, Electron unit-test harness,
mocha/electron from Editor `node_modules`) and acceptance criteria (status
`full`, executed files/suites/tests equal parsed counts, `failed: 0`,
`gap.fullSuite: true` / `gap.bounded: false`, byte-identical receipt, Oracle
tests and `Selfcheck` green). A `full` receipt with incomplete counts stays
bounded with an explicit reason. Tests
`Oracle_Writes_Deterministic_Metadata_Receipt`,
`Oracle_Summarizes_Diagnostics_And_Optional_Digests`,
`Oracle_Refuses_Missing_Editor_And_Malformed_Diagnostics`,
`Oracle_Records_Bounded_Execution_Receipt`,
`Oracle_Keeps_Bounded_Gap_When_Full_Receipt_Is_Incomplete`,
`Oracle_Accepts_Complete_Full_Suite_Receipt` and
`Oracle_Refuses_Malformed_Execution_Receipt`;
`cargo test -p Parity --test Oracle` 7/7 passes. Explicit bounded gap
(`gap.feasible: true`, `bounded: true`, `fullSuite: false`): the bounded
`VS Code` mocha subset ran with existing tooling (21 files / 43 suites / 234
tests of 120 files / 176 suites / 1226 tests; 99 files not executed), but full
`VS Code` test-suite execution still requires Editor node_modules, pnpm and the
mocha/electron harness and is not claimed.

**Policy Classification** - `Policy` performs deterministic AST call-fact
classification of `VS Code` API surfaces into `Policy.json` with effect and
strategy policy, observed stack evidence from `Harness/Events.json`, and a
closure digest. Current receipt: 550 surfaces = 370 `VSCodeAPI` + 173
`ExtHostRPC`

- 7 `Node` (pure 220, read 318, interactive 5, notify 4, mutating 2, external 1;
  strategies fuzz 542, mock 5, sandbox 2, skip 1) plus 22 `Policy::Corroborate`
  rows (15 Interactive, 4 Mock, 3 Skip) from 4 VS Code test files with exact
  byte/line/column spans; `route/policyMissing` 0. Digest
  `1121efb230854c887408e1477d698f6f5ea9cbcacbfd027bf0b01167aba6e84c`,
  sourceDigest
  `5273c8eeff2c1cb174b4a3aab0b6978a34630cc0c83ac9247b74e6344de4841d`; the
  embedded observed snapshot still records 1118 events
  (`5f3c2a9c2a3550568e4a80cb1150847933cd7ca7bb8c4df8ff47e9069fb1af82`) from the
  prior warm `Harness/Events.json` (current `Harness/Events.json` has 1118
  events, raw digest `5f3c2a9c...`; the Policy snapshot is pending
  regeneration). Policy tests 9+8+5 and Coverage 12 pass.

**Research Keys** - `Research/Keys` extracts source keys into
`Research/Keys/Keys.json` and `Keys.rs`: 3,665 rows, digest `b14e07ee...`;
research/driver only, product crates never import it.

**Schema Model** - `Schema::Parse::Fn_With_API` populates `Model.Types` from
`vscode.d.ts` (`Schema.json` `types`): 306 interfaces, 123 classes, 65 enums, 20
type aliases, 15 namespaces, 93 `const` variables, 156 functions and 55
`Event`-typed events. `Protocol::Parse` records every top-level `*Shape`
interface (including `ExtHost*` and digit-suffixed `Shape2`) with rich
`Host_Method` facts: parameter names/types/optionality/rest, `paramTypes`,
generic `typeParams`, `event`/`register` flags, `return`, `returnNames`,
`returnOptionalThenable` and `returnVoid`; `Inventory::Parse::Protocol` exposes
the same data as `shapeSignatures` beside the exact `shapeMethods` lists (171
plain shapes / 173 shape interfaces, 1017 `$` methods, 109 `$register*` methods,
170 proxy identifiers). Regenerated ledgers: `Target/Protocol.json` 983,274
bytes, SHA-256
`9970d94395c918c662444a626e33eb88538c476cb29c49f407679b025e02ae3d`;
`Target/Schema.json` 108,579 bytes, SHA-256
`200fbf108023353d1cb293710a88b1efa0861b9fc735b67d215af0aaa2ec06c1`.

**Fixpoint Flow and Gates** - `Flow` runs `Schema` → `Core::Surface::Table` →
`Surface` → `Map` → `Emit` → `Coverage` → `Reverse` → `Parity` pass by pass
until the digest repeats or the pass cap is reached (`Flow.json`); it records
`Flow::Revision` (FileSHA, ParserVersion, ModelRevision, 159 surface
fingerprints) in `revisions/Latest.json` + `<FileSHA>.json` and `Flow::Docs`
writes `Target/Docs/GOALS.md` from flow/coverage/parity/receipt numbers.
`Selfcheck` runs 12 gates in fixed order: `coverage`, `route`, `reverse` and
`reverse_determinism`, `parity` and `parity_determinism`, `naming`,
`fixture_round_trip`, `fixture_determinism`, `policy`, `receipts` and `tests`.
`route` calls `Coverage::Coverage::Check(WaterDir)` and fails on
`route/gap > 0`, `route/policyMissing > 0` or `unmatched > 0`; the partition
equation and counts live in `Coverage.json` under `route` (standard:
`.notes/standard/Water-Route/STANDARD.md`). It proves `reverse` and `parity` are
byte-deterministic across two runs, gates emitted identifiers and exact map rows
against `Schema.json`/`Dictionary.json`, regenerates the TypeScript fixtures
from the schema and reparses them, checks `Policy.json` and `receipts/`, runs
the Water crate test suites via cargo metadata (with a `WATER_SELFCHECK_TESTS`
recursion guard), and writes `Selfcheck.json`. The contract now has 12 checks
(coverage, route, reverse, reverse_determinism, parity, parity_determinism,
naming, fixture_round_trip, fixture_determinism, policy, receipts, tests); on
the current `Target/Coverage.json` all 12 checks pass (`ok: true`, route
declared 404 observed 402 policySkipped 1 unobservable 1 control 1 gap 0
policyMissing 0 unmatched 0; tests 380 passed / 0 failed across 76 suites). A
failing gate is recorded as `ok: false` while the sweep continues; the CLI exits
0 when `ok` is true and 1 otherwise.

**Incremental Revisions** - `Flow::Revision` records `FileSHA` (sha256 over the
four schema source files), `ParserVersion` (`Schema/0.1.0/oxc-0.163`),
`ModelRevision` (hex-encoded `Schema.json` bytes; 217,158 chars for 108,579
bytes), and 159 surface fingerprints; resume and diff report added/removed/
changed surfaces (current receipt: resumed true, all zero).

**Live Harness** - `Harness` composes the whole live run; `Harness::Supervisor`
owns argument validation, ephemeral `production` environment, Rest server cache
build/reuse, synthetic extension materialisation, inspector ports, node launch,
extension-host handshake/activation, probe install/attach/switch, drain, durable
store merge/export, process-group cleanup and log capture. Latest receipt: 1118
events (main target 1115 / ext-host target 3; 810 ok / 308 error; flow 637 ok /
13 error, fuzz/ok 102, fuzz/fail 292, synthetic/ok 34, ui/ok 32, mock/ok 5,
synthetic/fail 2, sandbox/fail 1; `CDP/switch` 2 total, 1 per target; synthetic
35 methods; environment production installed 0 (reused); `Harness/Events.redb`
present).

**Procedural Extension** - `Extension` builds a runnable `water-probe` extension
from `Extension.ts` (Rest-compiled), `Dictionary.json` and `Policy.json`:
strategy maps (`FuzzSkip`, `Fuzzable`, `Mock`, `Sandbox`), generated argument
samples from `API.json` (typed from schema `API_Params`: 320 params / 84 unique
names / 143 types), schema-derived `languages.register*Provider` call sites for
the synthetic path (35 methods in the latest run), and deterministic sequential
fuzz, UI drive and synthetic execution in selection order with no wall-clock
timeouts, deadlines or concurrency.

**UI Scenarios and Bounded Driver** - `Parity::UI::Generate` walks
`<Repo>/extensions/*/package.json` contribution manifests, derives one scenario
per unique `command`/`menu`/`view` ID, dedupes/sorts by `ID`, and writes
`<WaterDir>/UI.json` (`{counts,scenarios,source}`; 495 commands / 731 menu IDs /
6 views = 1232 unique scenarios). `Extension::Build::Copy_UI` copies `UI.json`
to `<Out>/UIScenarios.json` when present in both base and synthetic builds;
`Extension.ts` loads the copied table, drives at most `MaxUIScenarios = 32` safe
scenarios by `Kind` with `Step = Scenario.Id` (recording `ui/ok` or `ui/fail`),
and falls back to the fixed UI sequence when no scenario file or scenarios are
present. Receipt `receipts/UI.json`: scenarios 1232, observed 32, missing 1200,
ok 32, fail 0, steps 32, surfaces 1, extra 0, failures 0, source
`Target/UI.json`; 1200 scenarios remain unobserved.

**Ephemeral Environments** - `Environment` provisions a throwaway, role-scoped
**pnpm** environment (`development`, `production`, `extension`) from the
Editor's `package.json`; an up-to-date out directory is reused, otherwise it is
wiped and recreated, and the Editor tree is never modified.

**In-Process Typecheck** - `Typecheck` calls `tsrs` as a library with a custom
diagnostic sink and writes structured `diagnostics.json`; no CLI process is
spawned.

**Patched Node** - `Node` applies the unified patch with `git2` (never
`git apply` or a shell command), builds with `./configure` / `make` /
`make install`, resets and cleans the checkout even on failure, and returns
`<Prefix>/bin/node`. Two patches live under `Node/Patch/`: `Node.patch`
(`lib/surveyor.js`, realm policy entry and `setupSurveyor` preload) and
`Native.patch` (`src/water_hook.h` with `WaterNativeRecord` via `dlsym` plus
five C++ call sites in `node_file.cc`, `process_wrap.cc`, `spawn_sync.cc`,
`pipe_wrap.cc`, `tcp_wrap.cc`; six diff sections, `git apply --check` passes).
Verified (`cargo test -p Addon -p Node --no-fail-fast`: Addon 7/0, Node 7/0):
the custom Node at `Target/Environment/development/node/bin/node` (v28.0.0-pre)
loads `node:surveyor` and the rebuilt `Target/debug/probe.node`; live probe
reports native keys `open`, `drain`, `arm`, `armed`, `uv_handles`,
`uv_snapshot`, `record`, `flush` and 31 rows (Libuv 18 / Node 13, all
`Error:false`). Rebuild gap: the provisioned Node was built before
`Native.patch`, so the built binary has no `water_hook` call sites in
`src/*.cc`; the deep C++ call-site rows need a Node rebuild with `Native.patch`
applied, while the JS-level libuv binding rows and addon handle snapshot work
without it.

**Compile-Time TypeScript** - `Compile::Probe!` compiles a `.ts` file with
**Rest as a library** at compile time and expands to the emitted JavaScript
string literal - no build script, no separate step, no Rest binary.

---

## Current Receipts 📊

Snapshot from `Element/Water/Target/` (2026-12-20). Numbers are read from the
JSON ledgers, not hand-tracked.

| Ledger                                                        | Current values                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| ------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Flow (`Flow.json`)                                            | stale, pending regeneration: maxPasses 2, passes 2, stable true, pass 1 and pass 2 digest `99313e920b130f66df2ff004f449d1ddd546be61de4a4aa1b22f43651a0160c8` (live; 1478 then 1118 events, exit ok, port 9231), resumed true, added/removed/changed 0; Policy input file digest `14848c27513bbc0176d86b1849fb320b59c375f778a6f6be9c5866330512aa68`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| Revision (`revisions/Latest.json`)                            | fileSha `2f2f94feb0761163fdbfe678b8971974caa74945ffa79324834ef116c967699d`, parserVersion `Schema/0.1.0/oxc-0.163`, modelRevision hex of `Schema.json` bytes (217,158 chars for 108,579 bytes; not sha256), 159 surface fingerprints                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| Coverage (`Coverage.json`)                                    | legacy declared 471, emitted 836, observed 402, gap 4, policySkipped 1, control 1, unmatched 0; dictionaryDeclared 403, dictionaryObserved 367, schemaDeclared 68, schemaObserved 35; route declared 404 = observed 402 + policySkipped 1 (`VSCodeAPI/env/openExternal`) + unobservable 1 (`ExtHostRPC/ExtHostChatAgentsShape2`) + gap 0, control 1 (`CDP/switch`), unmatched 0, policyMissing 0; `Coverage::Check` / `Water Route` passes                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| Reverse (`Reverse.json`)                                      | declared 436, observed 401, emitted 403, artifacts 70, declared_only 33, dictionary_only 368, unmatched 228 raw (canonical Flow projection 1), aliases 35                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| Parity (`Parity.json`, `Replay.json`, `receipts/Parity.json`) | declared 404, observed 401, unexercised 3, match 108, mismatch 0, expected 293, aliases 35, fields 32; `reference` `pinned VS Code`, `candidate` `emitted Rust`, `independent: false`, `feasible: false`, `proven: false`, `status: Not_Proven`; no `replay` block in `Parity.json` or receipt; `Replay.json` `basis` `recorded_samples_vs_generated_native_table`, args 139 / match 28 / mismatch 111 / skipped 329 (295 error rows + 34 empty Args), expected 111, 111 diffs, class `Provider_Passthrough` 111 across 79 surfaces (no `Native`/`Relay`/`Discard` mismatches); SHA-256 `Parity.json` `08d90262...`, `Replay.json` `46e33a5c...`, `receipts/Parity.json` `f577ca25...`                                                                                                                                                                                                                                                                                                                                                                                         |
| Differential (`receipts/Differential.json`)                   | calls 288, cases 288, events 1118, match 7, mismatch 281, diffs 604 (result 260, error 190, chain 154), expected 70, seeds 3; mismatch classes `Missing_Surface` 438, `Expected_Failure` 70, `Provider_Passthrough` 88, `Chain_Stack_Head` 8 (no `Provider_Relay`/`Provider_Discard`/`Native_Mismatch`/`Provider_Unknown`); seeds `[459, 7, 20261220]`, primary 459, sample 96; `digests.cases` `756407fd080f08b7cadf442e3cf64858de492ed494b3285b68c2093828d66c6b`; input digests Events `5f3c2a9c...`, Parity `08d90262...`, Policy `c42afd29...`, surfaces `66a9ce07...`; parity 404/401/3/108/0/293; policy 550 surfaces; gap `feasible: false` (recorded `Harness/Events.json` upstream, generated `Surfaces.rs` tile model not emitted Rust crate, stack head/tile route chains only, no live VS Code upstream replay)                                                                                                                                                                                                                                                    |
| Oracle (`Oracle.json`, `receipts/Oracle.json`)                | scenarios 1402, suites 176, tests 1226, skipped 0, only 0, files 120 (3,216,910 bytes); corroboration 22 (15 Interactive, 4 Mock, 3 Skip); diagnostics 0, diagnosticsPresent 0, diagnosticsRows 0; execution status `bounded`, runner `mocha 12.0.3 / Node v24.22.3`, executed 21 files / 43 suites / 234 tests (233 passed, 0 failed, 1 skipped; `casesTotal` 234, `truncated` true, 64 sorted case rows); digests diagnostics null, policy `14848c27...`, events `5f3c2a9c...`, parity `ac350af6...`, execution `2f2f0577...`; byte-identical `Oracle.json` + `receipts/Oracle.json` (477,798 bytes, SHA-256 `a94ca4b582487b8a895912b0265d3b65f917f69733d966cf571f8cff7482610f`); policy `mode: bounded-mocha-subset`, `subset.scope: src/vs/workbench/api/test/common/**`, `fullSuite.supported: false` (Editor harness command/prerequisites/acceptance encoded); gap `feasible: true`, `bounded: true`, `fullSuite: false` (bounded `VS Code` mocha subset executed; 99 files not executed; full suite requires Editor node_modules, pnpm and the mocha/electron harness) |
| Shortcuts (`Shortcuts.json`)                                  | proposed 28, entries 28 (25 `pure`, 3 `grammar`)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| Policy (`Policy.json`)                                        | total 550 = 370 `VSCodeAPI` + 173 `ExtHostRPC` + 7 `Node`: pure 220, read 318, interactive 5, notify 4, mutating 2, external 1; strategies fuzz 542, mock 5, sandbox 2, skip 1; corroboration 22 rows (15 Interactive, 4 Mock, 3 Skip) from 4 files; digest `1121efb230854c887408e1477d698f6f5ea9cbcacbfd027bf0b01167aba6e84c`; sourceDigest `5273c8eeff2c1cb174b4a3aab0b6978a34630cc0c83ac9247b74e6344de4841d`; observed snapshot 1118 events (digest `5f3c2a9c2a3550568e4a80cb1150847933cd7ca7bb8c4df8ff47e9069fb1af82`; prior warm run, current `Harness/Events.json` 1118 events); `route/policyMissing` 0                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| Research Keys (`Research/Keys/Keys.json`)                     | 3,665 rows, digest `b14e07ee...`; research/driver only, product crates never import it                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| Schema / dictionary / fabric                                  | schema 1 interface `ILanguageFeaturesService` (32 fields, 1 method), 35 methods, 156 API functions across 16 namespaces (320 params, 84 unique names, 143 types), `types` 306 interfaces / 123 classes / 65 enums / 20 aliases / 15 namespaces / 93 variables / 156 functions / 55 events; protocol 171 shapes / 173 `shapeSignatures` / 1017 `$` methods / 109 `$register*` / 170 proxy identifiers; dictionary 403 surfaces; parameters 434; surface table 594 rows; fabric 254 members / 15 namespaces / 437 ports / 436 wires / 171 shapes / 1 weave                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| Harness (`Harness/Events.json`)                               | 1118 events (810 ok / 308 error; flow 637 ok / 13 error, fuzz/ok 102, fuzz/fail 292, synthetic/ok 34, ui/ok 32, mock/ok 5, synthetic/fail 2, sandbox/fail 1); main target 1115, ext-host target 3; `CDP/switch` 2 total (1 per target); synthetic 35 methods; environment production installed 0 (reused)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| CDP (`Harness/CDP.json`)                                      | 91 rows (2 `CDP` + 89 `Renderer`), port 9231, targets 2 sorted (`ws://127.0.0.1:52212/...`, `ws://127.0.0.1:9231/...`), events digest `84befd6c...`, file digest `f04a57560c1fcd99b03b45b5cfed102744bc38dcfb59ba7b70661319db86c3ff`; sidecar built by `Harness::CDP::Write` from the 1118-row warm `Events.json`; `receipts/CrossProcess.json` merges 91 rows without double counting (events 1118, CDP 2, Renderer 89, targets 2) and records `digests.cdpEvents` `f04a5756...`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| UI (`receipts/UI.json`)                                       | scenarios 1232, observed 32, missing 1200, ok 32, fail 0, steps 32, surfaces 1, extra 0, failures 0, source `Target/UI.json`; flows `ui/ok` 32, PIDs 1                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| Selfcheck (`Selfcheck.json`)                                  | 12 checks: coverage, route, reverse, reverse_determinism, parity, parity_determinism, naming, fixture_round_trip, fixture_determinism, policy, receipts (6 receipts), tests; `Selfcheck.json` is regenerated and green (`ok: true`, route declared 404 observed 402 policySkipped 1 unobservable 1 control 1 gap 0 policyMissing 0 unmatched 0; tests 380 passed / 0 failed across 76 suites)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| Mountain (`receipts/Mountain.json`)                           | status `verified`; dictionary 403 surfaces / 403 unique, map 403 exact rows, generated 402 rows (28 Native / 374 Passthrough) across 410 files / 408 `.rs`, 29 feature-map entries, 28 Native handlers, 28 shortcuts, 2 overrides; schema 1 interface / 32 fields / 35 methods / 156 API; unmappedSchemaFields 3, unmappedSchemaSymbols 4; 12 input digests (Map `f55ad068...`, Dictionary `6ce51d29...`, Schema `bc283b6c...`); `RPC_Route_Gate` 7/7 pass (565/565 dispatch, 3/3 gaps, 374 unclassified Passthrough, Silent 0, `Gate::Check` refusal)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| Tests                                                         | 247 `#[test]` in Water crates (221 in 21 `Test/*.rs` files + 26 inline) and 11 in `Substrate/Hosted`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |

Receipts agree (2026-12-20): `Policy.json` records 550 surfaces with digest
`1121efb2...` (sourceDigest `5273c8ee...`, file digest `c42afd29...`); its
embedded observed snapshot still records 1118 events (digest `5f3c2a9c...`) from
the prior warm run and is pending regeneration, while the current warm
`Harness/Events.json` has 1118 events (raw digest `5f3c2a9c...`, main 1115 /
ext-host 3, 810 ok / 308 error, `CDP/switch` 2 total / 1 per target).
`Flow.json` is stale and pending regeneration: it records `stable: true` (passes
2, pass 1 and pass 2 digest `99313e92...`, live 1478 then 1118 events,
port 9231) with the pre-update `Policy.json` file digest `14848c27...` as its
Policy input; `Flow.json` and `receipts/Oracle.json` carrying `14848c27...` must
be regenerated from the current Policy gate output. `Parity.json` records
declared 402 / observed 400 / unexercised 2 / match 107 / expected 293 /
mismatch 0 with comparison metadata `reference` `pinned VS Code`, `candidate`
`emitted Rust`, `independent: false`, `feasible: false`, `proven: false`,
`status: Not_Proven` and no `replay` block; its receipt embeds the current
Policy file digest `c42afd29...` and Events digest `5f3c2a9c...`. `Replay.json`
records replay 139 / 28 / 111 / 329 (`basis`
`recorded_samples_vs_generated_native_table`, expected 111, skipped 295 error +
34 empty Args, class `Provider_Passthrough` 111 across 79 surfaces, 111 diffs);
SHA-256 `Parity.json` `08d90262...`, `Replay.json` `46e33a5c...`,
`receipts/Parity.json` `f577ca25...`. `Target/Docs/GOALS.md` is regenerated
(digest `05da8475b7d3c6e61cb218e69ba2730a139d868cd49d1185cbd0f575c579cf6f`;
legacy 471 / 836 / 402 / 4; route 404 / 402 / 1 / 1 / 1 / 0; Parity 404 / 401 /
3 / 108). `Coverage.json` records `unmatched` 0, policyMissing 0 and the route
partition (declared 404, observed 402, policySkipped 1, unobservable 1, control
1, gap 0); the old raw `unmatched` 208 projection is superseded. `Selfcheck` has
12 checks including `route`; `Selfcheck.json` is regenerated and green
(`ok: true`, route declared 404 observed 402 policySkipped 1 unobservable 1
control 1 gap 0 policyMissing 0 unmatched 0, tests 380 passed / 0 failed across
76 suites, 6 receipts). `receipts/Differential.json` and
`receipts/CrossProcess.json` were refreshed with the 1118-event warm run
(`Differential` calls 288 / match 7 / mismatch 281 / diffs 604 / expected 70,
parity 404/401/3/108/0/293, policy 550 surfaces; `CrossProcess` events 1118,
flows 8, `CDP` 2, `Renderer` 89, targets 2, `digests.events` `5f3c2a9c...`).
`Harness/CDP.json` is the filtered CDP/Renderer sidecar (`Harness::CDP::Write`)
from that same warm run: 91 rows (2 `CDP` + 89 `Renderer`), port 9231, 2 sorted
targets, events digest `84befd6c...`, file digest
`f04a57560c1fcd99b03b45b5cfed102744bc38dcfb59ba7b70661319db86c3ff`.
`receipts/CrossProcess.json` merges those rows with multiset subtraction (no
double count: events 1118, `CDP` 2, `Renderer` 89, targets 2, cross-process flow
`flow`) and records `digests.cdpEvents` `f04a5756...`. `receipts/Mountain.json`
is `verified` and agrees with its inputs: `Map/Mountain.json` 403 exact rows,
`Dictionary.json` 403 surfaces / 403 unique, `Schema.json` 32 fields / 35
methods / 156 API / `types` 306 interfaces / 123 classes / 65 enums / 20 aliases
/ 15 namespaces / 93 variables / 156 functions / 55 events and `Shortcuts.json`
28 shortcuts; `ProviderLookup` passes 5/5 and writes it deterministically.
`Oracle.json` and `receipts/Oracle.json` are byte-identical (477,798 bytes,
SHA-256 `a94ca4b582487b8a895912b0265d3b65f917f69733d966cf571f8cff7482610f`) and
agree with their current inputs: policy file digest `14848c27...`, events digest
`5f3c2a9c...`, parity digest `ac350af6...`, execution digest `2f2f0577...`
(SHA-256 of `OracleExecution.json`, `status: bounded`, runner
`mocha 12.0.3 / Node v24.22.3`, 21 files / 43 suites / 234 tests, 233 passed / 0
failed / 1 skipped; `casesTotal` 234, `truncated` true, 64 sorted case rows),
corroboration 22 rows (15 Interactive, 4 Mock, 3 Skip) matches
`Policy::Corroborate`, and diagnostics are absent (0 rows, digest null; no
`Target/diagnostics.json` in this lane). The receipt encodes the bounded Oracle
policy (`policy.mode: bounded-mocha-subset`,
`subset.scope: src/vs/workbench/api/test/common/**`,
`fullSuite.supported: false` with Editor harness
command/prerequisites/acceptance) and records the bounded gap
(`gap.feasible: true`, `bounded: true`, `fullSuite: false`; 21 files / 43 suites
/ 234 tests of 120 / 176 / 1226, 99 files not executed) with the full-suite
blocker (Editor node_modules, pnpm and the mocha/electron harness); full suite
is not claimed.

## Research Keys (research-only)

`Element/Water/Research/Keys/` is a standalone `ResearchKeys` crate
(`[workspace]` opt-out, outside the Land workspace) that derives the
research/driver `Keys` fixture from the existing `Target` ledgers
(`Protocol.json`, `Schema.json`, `Dictionary.json`, `Policy.json`,
`Map/Mountain.json`) - never from VS Code TypeScript directly and never into a
product tree. Current fixture: `Keys.json` (1.1 MB) and `Keys.rs` (954 KB),
3,665 rows / 11 kinds (`RPC/Shape` 173, `RPC/Proxy` 89, `RPC/Register` 114,
`RPC/Event` 101, `RPC/Method` 848, `API/Type` 799, `API/Function` 150,
`API/Provider` 35, `Dictionary/Surface` 403, `Policy/Surface` 550, `Map/Tile`
403); every row carries `Provenance: source-key`, `Gate: Research/Keys` and
`Source: Target/...`. `Keys.json` SHA-256
`b14e07ee23c3475f91afea2fa10327e3441de6d08cd8d3d1342442675cb85083`; `Keys.rs`
SHA-256 `1412c4114d40c06fa2c75f972578506ebb9bd98e6629542bd20272b5f42ee90f`.
Generation is deterministic; the checked-in fixture still holds the earlier
3,661-row snapshot and must be regenerated (`cargo run --offline`).
`ResearchKeys boundary` reports
`crates=15 manifests=18 sources=2971 artifacts=2` with the two artifacts only
under `Element/Water/Research/Keys/`. Gate: `cargo test --offline` in
`Element/Water/Research/Keys` 7/7 pass - 4 `Test/Keys.rs`
(`Keys_Deterministic_And_Counts`, `Write_Matches_Checked_In_Fixture`,
`Refuses_Missing_Ledger`, `Refuses_Malformed_Ledger`) and 3 `Test/Boundary.rs`
(`Product_Planes_Are_Separated`, `Refuses_Product_Research_Dependency`,
`Refuses_Product_Keys_Artifact`). The fixture is research/driver only and never
product truth; product crates must not depend on or import it.

## Codebase Boundary Audit

Standard: `.notes/standard/Water-Route/CODEBASE-BOUNDARY.md`; full report:
`.notes/plan/Splash-Water/Codebase-Boundary-Audit.md` (2026-12-20).

- `Maintain Gate`: `MaintainBoundary` pass
  (`plane Maintenance owner Maintain; files 498 scanned; forbidden refs 0 files 0 deps 0; facades 0`);
  `ElementBoundary` pass
  (`16 Elements audited; all declare plane/owner and carry no forbidden artifacts`);
  `ResearchKeys boundary` test 3/3 pass; `Maintain::Test::Boundary` 2/2 pass.
- Product plane: no product `Cargo.toml`/`Source`/`Generated`/`Override`
  references `ResearchKeys`/`Research/Keys`/`Keys.json`/`Keys.rs`/
  `Classification.json` outside gate files; no product `pub use` facade; no
  local `Configuration/Classification.json` or `RouteState.json` in Mountain
  (`Mountain::RPC::Gate` reads Water `Coverage.json` route).
- `Water Emit` gate: `Emit::Gate::Require` reads `RouteState.json` (or
  `Target/RouteState.json`), requires `RouteState/0.1.0` and corroborated
  `ProductTile`, refuses `DriverCandidate -> ProductTile` and non-product rows
  before any write; `Emit` tests 40/40 pass. Current `RouteState` has
  `ProductTile 402` (402 `promotions`), so the gate accepts promoted surfaces
  (product `Generated` tree not regenerated).
- `RouteState` corroboration/promotion ledger: optional `Corroboration.json`
  maps independent agreeing observed rows to `Corroborated` and disagreeing rows
  to `Gap`/`Disagreement`; `Water Route --Promote` promotes corroborated rows
  and `RouteState::Fn` preserves promoted `ProductTile` rows while
  corroborated + gate + not gap, refusing `ProductTile_Corroboration_Lost`
  otherwise; `cargo test -p Flow --offline --test RouteState` 21/21 pass;
  `cargo test -p Flow -p Water --offline` 68 passed / 0 failed;
  `Target/RouteState.json` was regenerated after promotion and keeps
  `ProductTile 402` (total 551 / DriverCandidate 146 / Observed 0 / Classified 3
  / Corroborated 0 / ProductTile 402 / Gap 0; `corroborationRows` 402;
  `promotions` 402; `Target/Corroboration.json` 402 rows; rebuild with
  `Water RouteState --WaterDir Target`). Known open items:
  `VSCodeAPI/env/openExternal` is `policySkipped` (1) and not observed; Mountain
  `Boundary` 4/4 pass but reports `Uncorroborated product tiles` 402 because it
  subtracts the mutually exclusive `states.Corroborated` from
  `states.ProductTile` instead of counting per-row `Corroborated:true` (reported
  to the Mountain lane; Mountain not edited here), so its `Passed` is false.
- Remaining: route gate passes (gap 0 / observed 402;
  `Water Route --WaterDir Target` green); `ProductTile 402` / Mountain
  `Generated` 402 rows / 0 candidate rows; Mountain `Boundary` 4/4 pass
  (`Passed` true) and `RPC_Route_Gate` 7/7 pass after the concurrent
  `Mountain/Configuration/Source/RPC/Family.rs` lane landed;
  `Vine/Configuration/Generated/.Water_Emit.json` present (`Module.rs`,
  `RPC.rs`, `Water.proto`); Cocoon `Source/Protocol/MainContext.ts`
  `NativeHandlers` is a hand-authored reply table (temporary override); 11
  Elements lack Element-local boundary tests (shared gates cover them);
  `Maintain::Test::Boundary` 8/8 pass covering `Elements`/`Check_Elements`;
  `Selfcheck.json` is regenerated green (12 checks, tests 380 passed / 0 failed
  across 76 suites); no CI.

---

## Core Architecture Principles 🏗️

| Principle                      | Description                                                                                                                                                                                                   | Key Components                             |
| ------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------ |
| **VS Code Names Everything**   | `VS Code` is the only naming authority. `surface` = `VSCodeAPI/<namespace>/<method>` or `ExtHostRPC/<Shape>/$method`, `tile` = `Mountain/<surface>`, generated file = `Configuration/Generated/<surface>.rs`. | `Token`, `Map`, `Surface`, `Emit`          |
| **All JavaScript Is Compiled** | Every `.ts`/`.js` included, parsed, read, ingested or run from Rust is compiled by **Rest** and lives beside the `.rs` file that uses it. No JavaScript expression is built in Rust.                          | `Compile`, `Addon`, `Script`, `Extension`  |
| **Parameters Are Data**        | Parameters cross the boundary as data (`globalThis.__WaterParams`, CDP `Runtime.callFunctionOn` arguments); the code is compiled TypeScript.                                                                  | `Events::Parameters`, `Shock`, `Addon`     |
| **Deterministic Repository**   | Path is identity; canonical JSON sealed by SHA-256; idempotent upserts; sorted `BTreeSet` outputs; `Digest_Conflict` on two different digests for one key.                                                    | `Repository`, `Seal`, `Coverage`, `Parity` |
| **Two-Way Reconciliation**     | Forward generation and reverse observation meet in one ledger. The loop runs until the digest stops moving.                                                                                                   | `Flow`, `Coverage`, `Reverse`, `Parity`    |
| **Parity-Proven Native**       | `Parity::Shortcuts` proposes `Provider: Native` only for `Pure` surfaces with deterministic recorded samples; `Emit` emits them into `Surfaces::NATIVE`; authored overrides still win.                        | `Parity`, `Emit`                           |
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
        Map["Map - schema surface ↔ Tile"]:::forward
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

| Component       | Path                                          | Description                                                                                                                                                                                                                                            |
| --------------- | --------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Library Entry   | `Configuration/Source/Library.rs`             | Declares the Water modules and re-exports the generator/probe crates under `Water::*` names.                                                                                                                                                           |
| CLI             | `Configuration/Source/Binary.rs`              | `Water` CLI: `demo`, `vscode`, `map`, `surface`, `emit`, `schema`, `coverage`, `route`, `reverse`, `parity`, `policy`, `oracle`, `flow`, `selfcheck`, `docs`, `environment`, `typecheck`, `shock`, `switch`, `drain`, `harness`, `node`, `node-build`. |
| Fabric Model    | `Configuration/Source/Fabric.rs`              | Ports, wires and weaves; `Legal`, `Enumerate`, `Strand`.                                                                                                                                                                                               |
| Wafer / Tile    | `Configuration/Source/Wafer.rs`, `Tile.rs`    | Development working row and durable repository row; state machine transitions.                                                                                                                                                                         |
| Splash          | `Configuration/Source/Splash.rs`              | `Diff`, `Promote` and one full `Run` pass.                                                                                                                                                                                                             |
| Repository      | `Configuration/Source/Repository.rs`          | Path mapping, canonical JSON write/read and the CRDT `Merge` rule.                                                                                                                                                                                     |
| Seep / Layer    | `Configuration/Source/Seep.rs`, `Layer.rs`    | Hop validation and the layer chain (precedence tens, collision refusal).                                                                                                                                                                               |
| Profile / Event | `Configuration/Source/Profile.rs`, `Event.rs` | In/out calls, bytes, latency percentiles, error count and digest.                                                                                                                                                                                      |
| VSCode Adapter  | `Configuration/Source/VSCode.rs`              | Parses `vscode.d.ts`, `extHost.protocol.ts`, extension manifests and contrib areas into a `Fabric`.                                                                                                                                                    |
| Token           | `Configuration/Source/Token.rs`               | PascalCase splitting, plural-tolerant token equality, whole-name keys (logic lives in `Lexical`).                                                                                                                                                      |
| Core            | `Core/` (`Core`)                              | Light generation core: `Home`, `Input` (`Schema`/`Dictionary`/`Events`/`Rows`), `Join`, `Surface` identity owner + `Surface::Table` (`Target/SurfaceTable.{json,rs,ts}`), plus `Map`, `Surface` (`FeatureSurface`), `Emit`, `Token`.                   |
| Map             | `Map/` (`Map`)                                | Schema surface name map (`Map/Mountain.json`; 403 exact rows, no fuzzy matching).                                                                                                                                                                      |
| Surface         | `Surface/` (`Surface`)                        | FeatureSurface map (`Generated/Water/<Interface>.{rs,json}`); `Core::Surface` is the identity owner.                                                                                                                                                   |
| Emit            | `Emit/` (`Emit`)                              | Mountain `Configuration/Generated/` tree (`Contract`, `Surfaces` + `NATIVE`, `Module`, `Matrix`, per-surface), `Override/Water` overlay and shared `SurfaceTree` for `Cocoon`/`Common`/`Sky`/`Wind`/`Worker` (`SurfaceTable.ts`, `Module.ts`).         |
| Shock           | `Shock/` (`Shock`)                            | Probe from the outside: inspector resolve, connect, attach, call, drain, switch.                                                                                                                                                                       |
| Environment     | `Environment/` (`Environment`)                | Ephemeral, role-scoped pnpm environments.                                                                                                                                                                                                              |
| Typecheck       | `Typecheck/` (`Typecheck`)                    | In-process `tsrs` type-checking with structured diagnostics.                                                                                                                                                                                           |
| Harness         | `Harness/` (`Harness`)                        | Live `VS Code` server orchestration; `Supervisor` owns env, server cache, inspector ports, attach/switch/activation, drain, store merge/export and process-group cleanup.                                                                              |
| Node            | `Node/` (`Node`)                              | Node patch apply (`git2`), build and provision.                                                                                                                                                                                                        |
| Schema          | `Schema/` (`Schema`)                          | `VS Code` TypeScript schema parser (`languageFeatures.ts` + `extHost.api.impl.ts` + `vscode.d.ts` `types` inventory) and `extHost.protocol.ts` shape signatures (`Host_Method`, `Shape_Signatures`).                                                   |
| Coverage        | `Coverage/` (`Coverage`)                      | Declared/emitted/observed/gap ledger (`Coverage.json`).                                                                                                                                                                                                |
| Reverse         | `Reverse/` (`Reverse`)                        | Observed-to-schema normalization, `Reverse.json`, Mountain stubs.                                                                                                                                                                                      |
| Parity          | `Parity/` (`Parity`)                          | Replay parity classification (`Parity.json`), receipts (`receipts/Parity.json`), `Replay`, `Shortcuts` (`Shortcuts.json`) and the bounded test-suite `Oracle` (`Oracle.json` + `receipts/Oracle.json`).                                                |
| Policy          | `Policy/` (`Policy`)                          | Deterministic AST call-fact classification (`Policy.json`) and `Corroborate` test-span evidence.                                                                                                                                                       |
| Flow            | `Flow/` (`Flow`)                              | Two-way fixpoint (`Flow.json`), `Docs` (`Target/Docs/GOALS.md`), `Revision` (`revisions/*.json`) and `Selfcheck` (`Selfcheck.json`).                                                                                                                   |
| Events          | `Events/` (`Events`)                          | Probe memory: `Row`, ring `Store`, `Armed`, durable bbtree journal (`Durable`), live socket protocol (`Live`), `Parameters`, `Serialize`.                                                                                                              |
| Addon           | `Addon/` (`probe.node`)                       | napi-rs shell over `Events`: install, record, drain, open, flush, `Compile::Probe!("Probe.ts")`.                                                                                                                                                       |
| Compile         | `Compile/` (proc macro)                       | `Compile::Probe!`: compile `.ts` with Rest as a library at build time.                                                                                                                                                                                 |
| Script          | `Script/` (`Script`)                          | Injected scripts as separate `.ts` files compiled by Rest (`Attach`, `Call`, `Drain`, `Switch`).                                                                                                                                                       |
| Extension       | `Extension/` (`Extension`)                    | Procedural reverse-probe extension and synthetic provider call sites.                                                                                                                                                                                  |
| Example         | `Example/`                                    | Miniature demo fabrics and record/passthrough examples.                                                                                                                                                                                                |

---

## Crates 🧩

| Crate                                 | Path                        | Role                                                                                                                                                                                           |
| ------------------------------------- | --------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Water`                               | `Element/Water`             | Water itself (rlib + bin): model, unit, repository, Splash loop, CLI and `Water::*` re-exports.                                                                                                |
| `Core`                                | `Element/Water/Core`        | Light generation core: `Home`, `Input` shared readers, `Join`, `Surface` identity + `Surface::Table`; re-exports `Map`/`Surface`/`Emit`/`Token`.                                               |
| `Map`                                 | `Element/Water/Map`         | Schema surface name map (`Map/Mountain.json`; 403 exact rows).                                                                                                                                 |
| `Surface`                             | `Element/Water/Surface`     | FeatureSurface map (`Generated/Water/<Interface>.{rs,json}`); `Core::Surface` owns identity.                                                                                                   |
| `Emit`                                | `Element/Water/Emit`        | Mountain `Configuration/Generated/` tree (`Contract`, `Surfaces`+`NATIVE`, `Module`, `Matrix`), `Override/Water` overlay and shared `SurfaceTree` for `Cocoon`/`Common`/`Sky`/`Wind`/`Worker`. |
| `Shock`                               | `Element/Water/Shock`       | The probe from the outside (inspector attach, call, drain, switch).                                                                                                                            |
| `Environment`                         | `Element/Water/Environment` | Ephemeral, role-scoped pnpm environments.                                                                                                                                                      |
| `Typecheck`                           | `Element/Water/Typecheck`   | `tsrs` in-process type-checking.                                                                                                                                                               |
| `Harness`                             | `Element/Water/Harness`     | End-to-end live `VS Code` server run; `Supervisor` owns the loop and returns drained events JSON.                                                                                              |
| `Node`                                | `Element/Water/Node`        | Apply the Node patch with `git2`, build, reset and provision `<Prefix>/bin/node`.                                                                                                              |
| `Schema`                              | `Element/Water/Schema`      | `VS Code` TypeScript schema parser (`languageFeatures.ts` + `extHost.api.impl.ts` + `vscode.d.ts` `types`) and `extHost.protocol.ts` shape signatures (`Host_Method`, `Shape_Signatures`).     |
| `Coverage`                            | `Element/Water/Coverage`    | Declared/emitted/observed/gap coverage ledger (`Coverage.json`).                                                                                                                               |
| `Reverse`                             | `Element/Water/Reverse`     | Observed-to-schema normalization, `Reverse.json` and Mountain-side stubs.                                                                                                                      |
| `Parity`                              | `Element/Water/Parity`      | Replay parity classification (`Parity.json`), receipts, `Replay`, `Shortcuts` (`Shortcuts.json`) and `Oracle` (`Oracle.json`, `receipts/Oracle.json`).                                         |
| `Policy`                              | `Element/Water/Policy`      | Deterministic AST call-fact classification (`Policy.json`) and `Corroborate` test-span evidence.                                                                                               |
| `Flow`                                | `Element/Water/Flow`        | Two-way fixpoint (`Flow.json`), `Docs`, `Revision` and selfcheck gates (`Selfcheck.json`).                                                                                                     |
| `Events`                              | `Element/Water/Events`      | Probe memory: `Row`, `Store`, `Armed`, durable journal (`Durable`), live socket (`Live`), `Parameters`.                                                                                        |
| `Addon`                               | `Element/Water/Addon`       | napi-rs `cdylib` (`probe.node`): one file per concept plus `Probe.ts` and `build.rs`.                                                                                                          |
| `Compile`                             | `Element/Water/Compile`     | Proc macro `Compile::Probe!`: compile a `.ts` file with Rest as a library.                                                                                                                     |
| `Script`                              | `Element/Water/Script`      | Injected scripts (`Attach`, `Call`, `Drain`, `Switch`) as `.ts` files compiled by Rest.                                                                                                        |
| `Extension`                           | `Element/Water/Extension`   | Procedural reverse-probe extension, policy strategy maps, typed args from `API.json`, synthetic providers.                                                                                     |
| `ExampleRecord`, `ExamplePassthrough` | `Element/Water/Example/*`   | Example crates for the recorded and passthrough paths.                                                                                                                                         |

The `Water` model crate (`Configuration/Source`), `Core`, `Map`, `Surface` and
`Emit` carry no `Rest` or napi dependency; `Schema` and `Policy` use Rest's
parser helpers, and the addon is the only native edge. Water has 247 tests
across its crates (plus 11 in `Substrate/Hosted`).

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
- Events live in Rust memory (`Events::Store`, ring-bounded by
  `WATER_MAX_EVENTS`); children forward to the parent; `drain` serializes with
  `serde_json`. `Events::Durable::Store` adds an append-only journal with bbtree
  tables over it, exposed through the `Open` / `Flush` napi exports and the
  `WATER_EVENTS_SOCK` live socket line protocol (`Harness::Live` feeds the
  durable store).
- Shock (outside) attaches to one or more inspector/CDP endpoints, loads the
  addon in the target (`require(probe.node)` / `createRequire`), resumes the
  debugger, and drains the memory events via `Runtime.evaluate` → `Water Drain`.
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
│       ├── Atom.rs / Port.rs / Role.rs / Wire.rs / Weave.rs / Fabric.rs
│       ├── Wafer.rs            # Development working row and transitions
│       ├── Tile.rs             # Durable repository row
│       ├── State.rs            # Tile states
│       ├── Layer.rs / LayerKind.rs / Chain.rs
│       ├── Seep.rs / Check.rs  # One crossing of a wire
│       ├── Splash.rs           # Diff, Promote, Run
│       ├── Repository.rs       # Path, Read, Merge, Write, redb tables
│       ├── Profile.rs / Fold.rs
│       ├── Promoter.rs / Rule.rs / Load.rs / Classify.rs
│       ├── Gap.rs / Receipt.rs / Report.rs / Seal.rs / Event.rs
│       ├── VSCode.rs / Parse.rs / Report.rs
│       └── Token.rs            # Token helpers (logic in Lexical)
├── Core/
│   └── Source/                 # Home, Input/{Schema,Dictionary,Events,Rows},
│                               # Join/{Plain,Model,Meta,Row}, Surface/{Entry,
│                               # Load,Rows,Table}
├── Map/                        # Schema surface name map
├── Surface/                    # FeatureSurface map
├── Emit/                       # Generated/Override tree (Source/Module.md header)
├── Schema/                     # VS Code schema parser + vscode.d.ts types + protocol signatures + Unified + Fixture
├── Policy/                     # AST call-fact classification + Corroborate
├── Coverage/                   # Declared/emitted/observed/gap ledger
├── Reverse/                    # Normalization and stubs
├── Parity/                     # Replay parity, receipts, Shortcuts
├── Flow/                       # Flow, Docs, Revision, Selfcheck
├── Shock/                      # Inspector resolve/connect/attach/call/drain/switch
├── Harness/                    # Live orchestration + Supervisor + Live socket
├── Environment/                # Ephemeral pnpm envs
├── Typecheck/                  # tsrs in-process typecheck
├── Node/                       # Patch, build, provision Node
│   ├── Build.rs
│   └── Patch/Node.patch
├── Events/                     # Probe memory, Durable journal, Live socket
├── Addon/                      # probe.node (napi-rs) + Probe.ts
├── Compile/                    # Compile::Probe! proc macro
├── Script/                     # Attach/Call/Drain/Switch .ts compiled by Rest
├── Extension/                  # Procedural extension + Synthetic
├── Example/                    # Record / Passthrough examples
├── Research/Keys/              # Standalone ResearchKeys crate: Keys.json/Keys.rs fixture + boundary gate
├── Test/Assembly.rs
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

| Consumer        | How Water is Used                                                                                                                                                                                                                                                                  |
| --------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Mountain** ⛰️ | Depends on `Core` as a build-dependency; features `Water_Generated`/`Water_Override`; `Build.rs` calls `Core::Map`/`Core::FeatureSurface`/`Core::Emit`; compiles `Configuration/Generated/` (full emitted tree: 402 rows / 408 `.rs` files across 410 files) and `Override/Water`. |
| **Rest** 🌊     | Compiled by `Compile::Probe!` as a library at build time; builds or reuses the server for the live harness.                                                                                                                                                                        |
| **Common** 🧩   | Supplies `ProviderType::Enum` and the shared schema types the surface map is derived from.                                                                                                                                                                                         |
| **Cocoon** 🦋   | The extension host under test; receives the synthetic `water-probe` extension during the live run.                                                                                                                                                                                 |
| **Sky** 🌌      | The workbench whose `vscode` API is wrapped by the probe and fuzzed by the extension.                                                                                                                                                                                              |
| **SideCar** 🚃  | The Node binary the patched Node is provisioned into; `Node` returns `<Prefix>/bin/node`.                                                                                                                                                                                          |
| **Air** 🪁      | The background daemon that shares the workspace crate conventions and token helpers.                                                                                                                                                                                               |

### Naming Authority 🧭

`VS Code` is the only naming authority:

- `surface` = `VSCodeAPI/<namespace>/<method>` or `ExtHostRPC/<Shape>/$method`
- `tile` = `Mountain/<surface>`
- generated file = `Configuration/Generated/<surface>.rs`

The map is schema-derived only and carries no Mountain file paths. Generated and
FeatureSurface artifacts are owned by Mountain (`Configuration/Generated/`,
overlaid from `Override/Water/`); Water keeps its data map (`Map/Mountain.json`)
and `Target/` outputs, including the shared identity table
`Target/SurfaceTable.{json,rs,ts}`. Wind `056bbbc4` deleted its
`Configuration/Generated` tree; the 6 Wind tables are dead output pending Water
Emit dropping the Wind target. Wind reads
`Source/Configuration/{Route,RouteCatalog}.ts`; Sky resolves Wind's route
catalog through its `@codeeditorland/wind` dependency.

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
- A Node checkout for `Node` patch/build (patch lives in
  `Node/Patch/Node.patch`)

### Build 📦

```bash
cd Element/Water
cargo build -p Water
cargo build -p Addon   # produces Target/debug/probe.node (symlink, no cp)
```

### Test 🧪

```bash
# Run the Water assembly tests (13 tests)
cargo test -p Water

# Run the crate suites (247 Water tests total across 21 test files + inline)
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

```sh
# Demo: run the miniature demo
cargo run -p Water -- Demo

# VSCode: parse the vendored VS Code tree into Fabric.json + Dictionary.json + a tile
cargo run -p Water -- VSCode --Repo <Editor repo> --Dir <water-dir>

# Shock: load probe.node into one or more points (comma-separated)
WATER_PROBE_PATH=<abs>/probe.node cargo run -p Water -- Shock --Target 127.0.0.1:9231,127.0.0.1:9232 --Dir <water-dir>

# Switch: switch the probe on/off
cargo run -p Water -- Switch --Target 127.0.0.1:9231,127.0.0.1:9232 --Mode on|off

# Drain: drain the in-memory events from those points and run Splash
cargo run -p Water -- Drain --Target 127.0.0.1:9231,127.0.0.1:9232 --Dir <water-dir>

# Map: name map, schema surfaces -> Tile rows (Map/Mountain.json)
cargo run -p Water -- Map --WaterDir <water-dir>

# Emit: generated tree Configuration/Generated/<VSCode surface>.rs + Module.rs + Matrix.rs,
# Wind's Configuration/Generated/SurfaceTable.ts + Module.ts (dead output after Wind 056bbbc4 deleted the tree; pending Water Emit dropping the Wind target; Wind reads Source/Configuration/{Route,RouteCatalog}.ts), then Override/Water/** overlaid
cargo run -p Water -- Emit --Mountain <MountainRoot> --WaterDir <water-dir>

# Environment: ephemeral pnpm environment for a role (wipes and re-provisions the out dir)
cargo run -p Water -- Environment --Editor <Editor> --Out <out-dir> --Role development|production|extension

# Typecheck: tsrs type-checking as a library (no CLI process) over <dir>/tsconfig.json
cargo run -p Water -- Typecheck --Path <dir>

# Surface: FeatureSurface, ProviderType variant -> VS Code surface
cargo run -p Water -- Surface --Common <CommonRoot> --Mountain <MountainRoot> --WaterDir <water-dir>

# Schema: write Schema.json from the Editor's VS Code schema files
cargo run -p Water -- Schema --Editor <Editor> --WaterDir <water-dir>

# Coverage: compute the coverage ledger (declared/emitted/observed/gap + route partition)
cargo run -p Water -- Coverage --Editor <Editor> --WaterDir <water-dir>

# Route: run the hard route gate over Coverage.json (gap == 0, policyMissing == 0, unmatched == 0; exits non-zero on failure)
cargo run -p Water -- Route --WaterDir <water-dir>

# RouteState: rebuild RouteState.json from the Coverage.json route + Policy/Unobservable ledgers
cargo run -p Water -- RouteState --WaterDir <water-dir>

# Reverse: reverse observed events into Mountain-side stubs (Reverse.json)
cargo run -p Water -- Reverse --WaterDir <water-dir>

# Parity: classify replay parity and write Parity.json + receipts
cargo run -p Water -- Parity --WaterDir <water-dir>

# Flow: run the fixpoint flow (schema->SurfaceTable->surface->map->emit->coverage->
# reverse->parity) until digest-stable; --Live runs the live harness each pass
cargo run -p Water -- Flow --Editor <Editor> --WaterDir <water-dir> --MaxPasses 8 [--Live]

# Selfcheck: run the selfcheck gates and write Selfcheck.json
cargo run -p Water -- Selfcheck --WaterDir <water-dir>

# Docs: write GOALS.md metrics from flow/coverage/parity receipts
cargo run -p Water -- Docs --WaterDir <water-dir> --DocsDir <docs-dir>

# Node: apply the Node patch with git2 (optionally reset the checkout)
cargo run -p Water -- Node --Repo <Repo> --Patch <Patch> [--Reset]

# Harness: live VS Code server harness, env + Rest server + inspector + probe + drain;
# writes <water-dir>/Harness/Events.json and prints a summary JSON
cargo run -p Water -- Harness --Editor <Editor> --WaterDir <water-dir> --Port <port>

# NodeBuild: apply the Node patch, build Node into <prefix>, reset the checkout, print node path
cargo run -p Water -- NodeBuild --Repo <Repo> --Patch <Patch> --Prefix <Prefix>

# Policy: classify VS Code API surfaces into Policy.json
cargo run -p Water -- Policy --Editor <Editor> --Out <water-dir>

# Oracle: bounded VS Code test-suite oracle -> Oracle.json + receipts/Oracle.json
cargo run -p Water -- Oracle --Editor <Editor> --WaterDir <water-dir>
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
| `oxc_*`                                   | AST parsing for `Schema` and `Policy`                          |
| `bbtree`                                  | Ordered event tables in `Events::Durable`                      |
| `syn`, `prettyplease`                     | Rust source rendering/reading in `Hosted::Code` and `Emit`     |
| `Hosted`, `Lexical`, `Spatial`, `Tabular` | Workspace substrates for JSON, token helpers, paths and tables |
| `Common`                                  | Shared workspace types (workspace-internal crate)              |

---

## Compatibility 🔌

Water is designed to be compatible with:

| Target          | Integration                                                                                      |
| --------------- | ------------------------------------------------------------------------------------------------ |
| **Mountain** ⛰️ | Consumes `Core` as a build-dependency and compiles the generated tree and `Override/Water` rows. |
| **Rest** 🌊     | Compiled as a library by `Compile::Probe!`; builds or reuses the server in the live harness.     |
| **Common** 🧩   | Provides `ProviderType::Enum` and shared schema types for the FeatureSurface map.                |
| **Cocoon** 🦋   | Extension host under test; hosts the synthetic `water-probe` extension.                          |
| **Sky** 🌌      | Workbench whose `vscode` API is wrapped by the probe.                                            |
| **SideCar** 🚃  | Receives the patched Node binary from `Node`.                                                    |
| **Air** 🪁      | Shares workspace crate conventions and substrate dependencies.                                   |

---

## API Reference 📖

- **[Rust API Documentation](https://rust.documentation.water.editor.land/)** 📖
- [Emit](https://github.com/CodeEditorLand/Water/tree/Current/Emit/README.md) -
  generated contract, row table and override overlay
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
