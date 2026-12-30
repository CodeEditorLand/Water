# [Water][Water] 💧 - Deep Dive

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
[**Land**][Land] 🏞️ Code Editor. This document is the module-by-module reference
for the historical [Water][Water] 💧 model crate under `Configuration/Source/`:
the sixteen module directories, their files, data shapes, contracts, refusals,
limits and gates, plus the supporting row modules that complete the crate. The
crate survives only as a research archive excluded from the Cargo workspace.

Paths are relative to the [Water][Water] 💧 Element root. `<Mountain>`,
`<Vine>`, `<Cocoon>`, `<Wind>`, `<Rest>` and `<Common>` are placeholders for
sibling Element roots. `Target/` was the [Water][Water] 💧 output directory and
repository root by convention; it is deleted with the 2026-12-29 generation
retirement.

---

## Table of Contents 📑

1. [CLI](#cli-historical-research-source)
2. [Export](#export-retired-declaration)
3. [Fabric](#fabric)
4. [Layer](#layer)
5. [LayerKind](#layerkind)
6. [Node](#node)
7. [Profile](#profile)
8. [Promoter](#promoter)
9. [Repository](#repository)
10. [Role](#role)
11. [Seep](#seep)
12. [Splash](#splash)
13. [State](#state)
14. [Tile](#tile)
15. [VSCode](#vscode)
16. [Wafer](#wafer)
17. [Supporting Rows](#supporting-rows)
18. [Gates](#gates)
19. [Related Documentation](#related-documentation)

---

## CLI 📟 (historical research source)

The parser tree and the dispatch, retained in the research archive. `CLI.rs`
declares `Root`, `Run`, `Verb` and `Version`; `CLI::Root::Struct` is the clap
parser named [`Water`][Water] 💧 with one optional verb, and `CLI::Run::Fn`
dispatched each parsed verb to the crate that owned it. The archive is excluded
from the Cargo workspace and is not built; the generation verbs (`Emit`,
`Surface`) are retired.

### Files 📁

| Path                                           | Role                                                                                                                                                      |
| ---------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Configuration/Source/CLI.rs`                  | Declaration file: exposes `Root`, `Run`, `Verb` and `Version`.                                                                                            |
| `Configuration/Source/CLI/Root.rs`             | `Struct`: the clap root parser [`Water`][Water] 💧 with one optional `Verb`; no global flags.                                                              |
| `Configuration/Source/CLI/Verb.rs`             | `Enum`: the closed set of [Water][Water] 💧 verbs, one variant per command spelling.                                                                       |
| `Configuration/Source/CLI/Run.rs`              | `Fn`: the exhaustive dispatcher; `None` returns `Ok(())` without doing anything.                                                                          |
| `Configuration/Source/CLI/Version.rs`          | `Identity`: version string from `LAND_BUILD_IDENTITY` when emitted, else `CARGO_PKG_VERSION`.                                                             |
| `Configuration/Source/CLI/Run/Drain.rs`        | Drains in-memory events from inspector targets, folds events, and runs `Splash::Run`.                                                                     |
| `Configuration/Source/CLI/Run/VSCode.rs`       | Parses the `VS Code` repository and writes `Fabric.json`, `Dictionary.json`, `Protocol.json`, `Promoter.json`, `Parameters.json`, `UI.json` and one tile. |
| `Configuration/Source/CLI/Run/Collect.rs`      | Recursive tree walk for the historical emit check: calls back with a slash-normalised relative path and file bytes.                                       |
| `Configuration/Source/CLI/Run/Compare_Tree.rs` | Compares one emitted tree with the committed one and pushes `changed:`/`missing:`/`extra:` rows (historical emit check).                                  |
| `Configuration/Source/CLI/Run/Emit_Check.rs`   | Historical: emitted into a temporary tree and compared it with the committed trees (R22 gate); the Emit crate is deleted.                                 |

### Contract 📜

- `CLI::Verb::Enum` was the closed verb set: `Demo`, `VSCode`, `Shock`,
  `Switch`, `Drain`, `Map`, `Dictionary`, `SurfaceTable`, `Emit` (retired),
  `Environment`, `Typecheck`, `Schema`, `Coverage`, `Route`, `Corroborate`,
  `RouteState`, `Routes`, `Reverse`, `Parity`, `Flow`, `Selfcheck`, `Docs`,
  `Node`, `Harness`, `NodeBuild`, `Policy`, `Oracle`. The parser source survives
  in the research archive, which is excluded from the Cargo workspace and not
  built.
- Every command spelling is written with `#[command(name = "...")]` and every
  long flag with `#[arg(long = "...")]`; the parser is the single definition of
  the command surface.
- `CLI::Run::Fn` matches `CLI::Verb::Enum` exhaustively; a verb cannot be parsed
  and silently ignored. A verb failure returns its error, `Main` prints
  `Error: <cause>` and exits 1.
- Historically, `Emit --Check` was the R22 gate: it emitted into a temporary
  [Mountain][Mountain] ⛰️ tree, seeded authored override modules from the
  committed tree, and compared the declared
  `<Mountain>/Configuration/Generated/Surface` tree and, when a
  [Water][Water] 💧 overlay existed, the
  `<Mountain>/Configuration/Override/Surface` tree with the committed trees. An
  absent committed tree was not a difference. The Emit crate and this gate are
  retired (deleted 2026-12-29).
- `VSCode` writes `Fabric.json`, `Dictionary.json`, `Protocol.json`,
  `Promoter.json`, `Parameters.json`, `UI.json` and one tile into the
  repository. `Drain` runs `Shock::Shock::MultiDrain` and `Splash::Run` over the
  repository at the supplied root.

### Limits ⚠️

- `CLI::Root::Struct` holds no flags; flags belong to the verb that reads them.
- `CLI::Run::VSCode` writes to `Root` even when a later JSON write fails, and
  the JSON writes ignore their errors.
- `CLI::Run::Drain` skips a payload entry without a `Port` and skips a non-array
  payload with no message.
- Historically, `Emit --Check` compared only trees the repository carried; the
  Emit crate is deleted.

---

## Export 📦 (retired declaration)

Historically, [Water][Water] 💧's custom export dialect and payload contracts
were scanned by [Exchange][Exchange] 🔁. The two constants declared the parity
dialect and its three payload contracts. The declaration is deleted: Water is a
workspace-excluded research archive and Exchange no longer projects it as a
current product export (see [Research.md](../../Research.md)).

### Deleted files 📁

| Path (deleted)                           | Historical role                                                 |
| ---------------------------------------- | --------------------------------------------------------------- |
| `Configuration/Source/Export.rs`         | Declaration file exposing `DIALECT` and `EXPORTS`.              |
| `Configuration/Source/Export/DIALECT.rs` | `Const`: `water.parity@0.1\|surface,route,ledger`.              |
| `Configuration/Source/Export/EXPORTS.rs` | `Const`: the `surface`, `route` and `ledger` payload contracts. |

The `Export` module declaration was also removed from
`Configuration/Source/Interface.rs` and the crate-root re-export from
`Configuration/Source/Library.rs`.

### Contract 📜

- `DIALECT::Const` was `water.parity@0.1|surface,route,ledger`.
- `EXPORTS::Const` used the [Exchange][Exchange] 🔁
  `operation|inputs|outputs|requires|provides` grammar:

```text
surface|water.surface|water.surface|filesystem|water-surface
route|water.route|water.route|filesystem|water-route
ledger|water.ledger|water.ledger|filesystem|water-ledger
```

- The value stayed parseable by
  `Composite::Vocabulary::Dialect::Dialect::Struct::Parse`.

### Limits ⚠️

- Declaration only: the deleted module held constants and no runtime behaviour.
- The constants were the contract; callers owned validation of exported
  payloads.

---

## Fabric 🧵

The parsed, technology-agnostic graph: ports, wires, weaves, roles and atoms,
with the operations that decide transport legality and enumerate legal paths.

### Files 📁

| Path                                         | Role                                                                                |
| -------------------------------------------- | ----------------------------------------------------------------------------------- |
| `Configuration/Source/Fabric.rs`             | `Struct`: `Port`, `Wire`, `Weave`; `Find` returns the first matching port.          |
| `Configuration/Source/Fabric/Find.rs`        | `Struct::Find(&self, ID)`; returns `None` for an unknown port id.                   |
| `Configuration/Source/Fabric/Legal.rs`       | `Fn(Fabric, From, To, Transport) -> bool`; both endpoints must list the transport.  |
| `Configuration/Source/Fabric/Enumerate.rs`   | `Fn(Fabric, ID, Selection) -> Result<Weave, String>`; validates a selection.        |
| `Configuration/Source/Fabric/Strand.rs`      | `Fn(Fabric, From, To, MaxDepth) -> Vec<Vec<String>>`; simple paths, shortest first. |
| `Configuration/Source/Fabric/Strand/Walk.rs` | Recursive simple-path walk with cycle and depth guards.                             |
| `Configuration/Source/Port.rs`               | `Port::Struct`: `ID`, `Role`, `Transports`, `Techs`, `In`, `Out`.                   |
| `Configuration/Source/Wire.rs`               | `Wire::Struct`: `From`, `To`, `Transports`, `Atoms`, `Cost`.                        |
| `Configuration/Source/Weave.rs`              | `Weave::Struct`: `ID`, `Selection`.                                                 |
| `Configuration/Source/Role.rs`               | `Role::Enum`: `Surface`, `Boundary`, `Host`, `Capability`.                          |
| `Configuration/Source/Atom.rs`               | `Atom::Struct`: `ID`, `Shape`, `Bytes`, `Direction`.                                |

### Data shapes 🧾

| Shape    | Fields                                                                                                             |
| -------- | ------------------------------------------------------------------------------------------------------------------ |
| `Fabric` | `Port: Vec<Port>`, `Wire: Vec<Wire>`, `Weave: Vec<Weave>`                                                          |
| `Port`   | `ID: String`, `Role: Role`, `Transports: Vec<String>`, `Techs: Vec<String>`, `In: Vec<String>`, `Out: Vec<String>` |
| `Wire`   | `From: String`, `To: String`, `Transports: Vec<String>`, `Atoms: Vec<String>`, `Cost: u64`                         |
| `Weave`  | `ID: String`, `Selection: BBTreeMap<String, String>`                                                               |
| `Atom`   | `ID: String`, `Shape: String`, `Bytes: usize`, `Direction: String`                                                 |
| `Role`   | `Surface`, `Boundary`, `Host`, `Capability`                                                                        |

### Contract 📜

- `Fabric::Legal` returns true only when both `From` and `To` are ports in the
  `Fabric` and both list `Transport` in `Transports`; otherwise `false`.
- `Fabric::Enumerate` requires every port to have a selection entry whose
  technology is in that port's `Techs`, and every wire to have at least one
  transport legal for both endpoints. It returns a `Weave` with the supplied
  `ID` and a clone of the selection.
- `Fabric::Strand` depth-first enumerates simple paths over `Fabric.Wire`,
  bounded by `MaxDepth`, never revisits a port on the current path, and sorts
  paths shortest first. `Strand::Walk` enforces the cycle and depth guards.
- `Fabric::Find` returns the first port whose `ID` equals the requested id.

### Refusals ⛔

- `Enumerate` refuses a port missing from `Selection` as
  `Weave_Missing_Port:<Port>`.
- `Enumerate` refuses a technology outside the port's `Techs` as
  `Weave_Unknown_Tech:<Port>:<Tech>`.
- `Enumerate` refuses a wire with no legal transport as
  `Weave_Illegal_Wire:<From>-><To>`.

### Limits ⚠️

- `Fabric` does not validate the graph or enforce unique port ids; `Find`
  returns the first match.
- `Enumerate` checks one candidate selection rather than searching for a
  satisfying one; it does not reject extra selection entries that name no port,
  duplicate port ids or invalid wire atoms.
- `Legal` does not require a `Wire` between the endpoints and does not check
  atoms, direction or weave membership.
- `Strand` treats wire cost only as annotation, does not deduplicate paths, does
  not validate that `From` and `To` exist, and returns no zero-length path when
  `From == To`.
- `Atom` requires a `Shape` field at construction but does not validate that
  `ID` or `Shape` is non-empty, that `Direction` is `request` or `event`, or
  that `Bytes` is correct.

---

## Layer 🧅

The middleware row over a tile and the onion chain. `Layer::Chain::Fn` orders
layers by precedence; `Layer::Chain::Trace` renders the enter/provider/exit
trace.

### Files 📁

| Path                                        | Role                                                                                                   |
| ------------------------------------------- | ------------------------------------------------------------------------------------------------------ |
| `Configuration/Source/Layer.rs`             | `Layer::Struct`: `ID`, `Tile`, `Kind`, `Handler`, `Precedence`, `When`, `State`, `Why`, `Digest`.      |
| `Configuration/Source/Layer/Chain.rs`       | Declaration file exposing `Chain::Fn` and `Chain::Trace`.                                              |
| `Configuration/Source/Layer/Chain/Fn.rs`    | Stable sort ascending by `Precedence`; refuses duplicate precedence.                                   |
| `Configuration/Source/Layer/Chain/Trace.rs` | `enter:<Precedence>:<Kind>:<Handler>` rows, `provider`, then `exit:...` rows in descending precedence. |

### Data shapes 🧾

| Shape   | Fields                                                                                                                                                  |
| ------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Layer` | `ID: String`, `Tile: String`, `Kind: LayerKind`, `Handler: String`, `Precedence: u32`, `When: String`, `State: String`, `Why: String`, `Digest: String` |

### Contract 📜

- `Layer::Chain::Fn::Fn` returns the layers sorted ascending by `Precedence`
  with a stable sort.
- `Layer::Chain::Trace::Fn` returns `enter:<Precedence>:<Kind>:<Handler>` for
  each layer in ascending precedence, then `provider`, then
  `exit:<Precedence>:<Kind>:<Handler>` in descending precedence.
- `Precedence` values are tens: the six layer kinds are ordered by precedence
  (10, 20, 30, ...), and the chain refuses a collision.

### Refusals ⛔

- Duplicate `Precedence` is refused as `Precedence_Collision` after the sorted
  adjacent-pair scan; `Trace` propagates the same refusal.

### Limits ⚠️

- Does not validate `Kind`, `State`, `Handler` or `Digest` values.
- Does not deduplicate layers or renumber precedence.
- Does not define the runtime behaviour of each kind; it orders layers and
  prints the trace.

---

## LayerKind 🏷️

The closed set of middleware kinds and its stable string label.

### Files 📁

| Path                                    | Role                                                      |
| --------------------------------------- | --------------------------------------------------------- |
| `Configuration/Source/LayerKind.rs`     | `Enum`: six layer kinds.                                  |
| `Configuration/Source/LayerKind/Str.rs` | `Enum::Str(&self) -> &'static str`: PascalCase kind name. |

### Contract 📜

`LayerKind::Enum` is `Middleware`, `Guard`, `Override`, `Retire`, `Rollback` or
`Relay`. `Str` returns the variant's PascalCase name.

### Limits ⚠️

- Pure label lookup; it does not parse a kind from text and does not define the
  runtime behaviour of each kind.

---

## Node 💻

The `Node` source module applies and resets the unified Node patch through
`git2`. The sibling `Node/` crate owns the full patch/build/provision story.

### Files 📁

| Path                                 | Role                                                                                                                     |
| ------------------------------------ | ------------------------------------------------------------------------------------------------------------------------ |
| `Configuration/Source/Node.rs`       | Declaration file exposing `Apply` and `Reset`.                                                                           |
| `Configuration/Source/Node/Apply.rs` | `Fn(Repo, Patch)`: opens `Repo` with `git2`, reads the patch bytes, builds a `git2::Diff` and applies it to the workdir. |
| `Configuration/Source/Node/Reset.rs` | `Fn(Repo)`: restores the workdir to HEAD with a forced checkout.                                                         |
| `Node/Build.rs`                      | Sibling crate helper: apply, build and provision Node.                                                                   |
| `Node/Source/Library.rs`             | Sibling crate root exposing `Node::Build`.                                                                               |
| `Node/Patch/Node.patch`              | Unified diff: `<Node>/lib/surveyor.js`, realm policy entry and `setupSurveyor` preload.                                  |
| `Node/Patch/Native.patch`            | Unified diff: `<Node>/src/water_hook.h` plus five C++ call sites.                                                        |
| `Node/README.md`                     | Patch, build and provision reference.                                                                                    |

### Contract 📜

- `Apply` uses `git2::Repository::open`, `Diff::from_buffer` and
  `Repository::apply` with `ApplyLocation::WorkDir`. It never invokes `git` or a
  shell command.
- `Reset` uses `checkout_head` with a forced checkout builder. A forced checkout
  discards workdir modifications.
- `Node.patch` adds `<Node>/lib/surveyor.js`, the realm policy entry and the
  `setupSurveyor` preload; `Native.patch` adds `<Node>/src/water_hook.h` and the
  five call sites in `node_file.cc`, `process_wrap.cc`, `spawn_sync.cc`,
  `pipe_wrap.cc` and `tcp_wrap.cc`.

### Refusals ⛔

- `Apply` refuses a missing or unreadable patch with `Patch_Missing` and an
  unopenable repository or a patch that fails to parse or apply with the git2
  error string.
- `Reset` refuses an unopenable repository or a failed checkout with the git2
  error string.

### Limits ⚠️

- `Apply` does not create or initialise a repository and does not verify patch
  provenance or target paths.
- `Reset` discards workdir changes.
- The C++ call-site rows require a Node rebuild with `Native.patch` applied; the
  JS-level libuv binding rows and addon handle snapshot work without it.

---

## Profile 📊

Measured in/out behaviour per port, folded from observed events.

### Files 📁

| Path                                   | Role                                                                                  |
| -------------------------------------- | ------------------------------------------------------------------------------------- |
| `Configuration/Source/Profile.rs`      | `Profile::Struct`: per-port call, byte, latency and error measurements plus `Digest`. |
| `Configuration/Source/Profile/Fold.rs` | `Fn(Events) -> Vec<Profile>`: groups events by `Port` and aggregates.                 |

### Data shapes 🧾

| Shape     | Fields                                                                                                                                                  |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Profile` | `Port: String`, `InCalls: u64`, `InBytes: u64`, `OutCalls: u64`, `OutBytes: u64`, `LatencyP50: u64`, `LatencyP95: u64`, `Errors: u64`, `Digest: String` |
| `Event`   | `Port: String`, `ArgsBytes: usize`, `ResultBytes: usize`, `DurationMS: u64`, `Error: bool`, `Flow: String`, `Stack: Vec<String>`                        |

### Contract 📜

- `Fold` groups events by `Port` in a `BTreeMap` so rows are sorted by port id.
- Per port, `InCalls` and `OutCalls` are the event count, `InBytes` sums
  `ArgsBytes`, `OutBytes` sums `ResultBytes`, `Errors` counts error events, and
  `LatencyP50` / `LatencyP95` index the sorted `DurationMS` values at `len / 2`
  and `(len * 95 / 100).min(len - 1)`.
- `Digest` is the SHA-256 seal of
  `Port|InCalls|InBytes|OutCalls|OutBytes|LatencyP50|LatencyP95|Errors`.
- Empty input folds to an empty row list.

### Limits ⚠️

- Percentiles are nearest-index selections over observed durations, not
  interpolated; `P50` is the upper middle element for even counts.
- `OutCalls` equals `InCalls`; each event counts once in both directions.
- Does not preserve event order and does not validate port ids.
- `Profile` does not validate fields, compute percentiles or verify `Digest`.

---

## Promoter 🚀

Rules-as-data for mechanical promotion. A rule row carries a match pattern, a
class, a factory template and a parity tag; `Load` reads `Promoter.json` or
falls back to defaults; `Classify` returns the first matching rule.

### Files 📁

| Path                                             | Role                                                                                        |
| ------------------------------------------------ | ------------------------------------------------------------------------------------------- |
| `Configuration/Source/Promoter.rs`               | Declaration file exposing `Rule`, `Load` and `Classify`.                                    |
| `Configuration/Source/Promoter/Rule.rs`          | `Rule::Struct`: `Match`, `Class`, `Template`, `Parity`.                                     |
| `Configuration/Source/Promoter/Rule/To_Value.rs` | `To_Value`: wire object with lowercase `match`, `class`, `template`, `parity`.              |
| `Configuration/Source/Promoter/Load.rs`          | Declaration file exposing `Base`, `Defaults` and `Fn`.                                      |
| `Configuration/Source/Promoter/Load/Base.rs`     | Three built-in base rules.                                                                  |
| `Configuration/Source/Promoter/Load/Defaults.rs` | `Base` plus `VSCodeAPI/window/show*` mechanical `discard-noop` nullack.                     |
| `Configuration/Source/Promoter/Load/Fn.rs`       | Reads `Target/Promoter.json` or returns `Defaults`.                                         |
| `Configuration/Source/Promoter/Classify.rs`      | First matching rule, otherwise `{Match: "*", Class: "semantic", Template: "", Parity: ""}`. |

### Data shapes 🧾

| Shape  | Fields                                                                                                                                                                                          |
| ------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Rule` | `Match: String` (exact port id or prefix ending in `*`), `Class: String` (`mechanical`, `semantic`, `passthrough`), `Template: String`, `Parity: String` (`recorded`, `passthrough`, `nullack`) |

### Contract 📜

- `Load::Base::Fn` returns three rules: `Node/*` mechanical `rust-node`
  recorded, `ExtHostRPC/*` mechanical `relay-row` passthrough, and `Example/*`
  passthrough `passthrough` recorded.
- `Load::Defaults::Fn` returns `Base` plus `VSCodeAPI/window/show*` mechanical
  `discard-noop` nullack.
- `Load::Fn::Fn` reads `Target/Promoter.json`, takes the `rules` array and
  parses each object with string `match` and `class` fields; optional `template`
  and `parity` default to empty. It returns `Defaults` when the file or `rules`
  array is missing, or when no valid rule parsed.
- `Classify::Fn` scans rules in order and returns a clone of the first match. A
  pattern ending in `*` matches by `starts_with` on the prefix before `*`; any
  other pattern matches by exact equality. No match returns the semantic
  fallback.

### Limits ⚠️

- Supports only a trailing `*` prefix wildcard; no globs, regex or escaping. The
  bare pattern `*` matches every port because its prefix is empty.
- Rule order decides ties: later matching rules are never consulted.
- `Load` does not report parse errors or skipped entries and does not validate
  `class`, `template` or `parity` values.
- `Rule` does not validate its field values or pattern syntax.

---

## Repository 🗄️

The files and redb repository. `Repository` maps a row key to a path, writes a
tile to the redb `Tile` table and its projection file, reads a tile with a file
fallback, and merges rows by digest.

### Files 📁

| Path                                                 | Role                                                                                             |
| ---------------------------------------------------- | ------------------------------------------------------------------------------------------------ |
| `Configuration/Source/Repository.rs`                 | Declaration file exposing `Handle`, `Path`, `Write`, `Read`, `Merge`, `Database` and `Table`.    |
| `Configuration/Source/Repository/Handle.rs`          | `Handle::Struct` rooted at `Root`; `New` stores the root without touching the filesystem.        |
| `Configuration/Source/Repository/Handle/New.rs`      | `Struct::New(Root)`.                                                                             |
| `Configuration/Source/Repository/Database.rs`        | Opens or creates `Target/Water.redb` with `redb::Database::create`; caches one root per process. |
| `Configuration/Source/Repository/Database/Cache.rs`  | Process-wide `OnceLock<Mutex<Option<(PathBuf, Arc<Database>)>>>`.                                |
| `Configuration/Source/Repository/Table.rs`           | Table definitions: `Tile` and `Receipt`.                                                         |
| `Configuration/Source/Repository/Table/Tile.rs`      | `Tile` table keyed by `<Route>/<Surface>`, value canonical tile JSON.                            |
| `Configuration/Source/Repository/Table/Receipt.rs`   | `Receipt` table keyed by `receipt:<id>`, value receipt JSON.                                     |
| `Configuration/Source/Repository/Path.rs`            | `Path::Fn`, `Path::Clone`, `Path::Receipt`.                                                      |
| `Configuration/Source/Repository/Path/Fn.rs`         | `Target/Tile/<Route>/<slug(Surface)>.json`, slugging `/`, `.` and `$`.                           |
| `Configuration/Source/Repository/Path/Clone.rs`      | `Target/Tile/<Route>/<slug(Surface)>@<Depth>.json`.                                              |
| `Configuration/Source/Repository/Path/Receipt.rs`    | `Target/receipts/<slug(ID)>.json`, slugging `/`, `:` and `.`.                                    |
| `Configuration/Source/Repository/Read.rs`            | Reads `<Route>/<Surface>` from the `Tile` table, else the projection file.                       |
| `Configuration/Source/Repository/Write.rs`           | Canonical JSON, `Merge`, redb insert and projection write.                                       |
| `Configuration/Source/Repository/Write/Canonical.rs` | Canonical tile JSON with a trailing newline.                                                     |
| `Configuration/Source/Repository/Write/Row.rs`       | Serialization view whose field order defines JSON key order.                                     |
| `Configuration/Source/Repository/Merge.rs`           | CRDT rule: none writes, same digest is a no-op, different digest is `Digest_Conflict`.           |

### Data shapes 🧾

| Shape           | Fields                                                                                                                          |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| `Handle`        | `Root: PathBuf`                                                                                                                 |
| `Tile`          | `ID`, `Route`, `Surface`, `Provider`, `Handler`, `To`, `Via`, `State`, `Parent`, `Depth`, `Flow`, `Owner`, `Evidence`, `Digest` |
| `Receipt`       | `ID`, `Tile`, `Event`, `By`, `Why`, `Before`, `After`, `Evidence`, `Digest`                                                     |
| `Tile` table    | key `<Route>/<Surface>`, value canonical tile JSON                                                                              |
| `Receipt` table | key `receipt:<id>`, value receipt JSON                                                                                          |

### Contract 📜

- `Handle::New` is total and does not create, validate or lock `Root`.
- `Database::Fn` ensures `Root` exists, opens or creates `Target/Water.redb`,
  returns a shared `Arc<Database>`, and reuses the cached entry for a repeated
  call with the same `Root`.
- `Path::Fn::Fn` returns `Target/Tile/<Route>/<slug(Surface)>.json`;
  `Path::Clone::Fn` adds `@<Depth>`; `Path::Receipt::Fn` returns
  `Target/receipts/<slug(ID)>.json`.
- `Write::Canonical::Fn` renders the tile through the private `Row` view with
  `serde_json` and appends `\n`.
- `Write::Fn` chooses the clone path when `Depth > 0 && Parent.is_some()` and
  the base path otherwise, reads the current `Tile` table value, applies
  `Merge`, returns `Ok("Unchanged")` on a digest match, otherwise inserts the
  row in one redb write transaction, commits, writes the projection file and
  returns `Ok("Written")`.
- `Merge::Fn` seals `Current` and `Next` with SHA-256: no current value writes,
  matching digests are a no-op, differing digests are refused as
  `Digest_Conflict`. It never applies last-writer-wins on differing content.
- `Read::Fn` looks up `<Route>/<Surface>` in the `Tile` table and returns its
  text when present; otherwise it returns the content of the projection file at
  `Path::Fn::Fn(Root, Route, Surface)` when present.

### Refusals ⛔

- `Write` propagates `Digest_Conflict` from `Merge`, and database, table or file
  errors as their error strings.
- `Database` refuses a poisoned cache mutex with `Database_Cache_Poisoned` and a
  directory or database creation failure with the underlying error string.
- `Read` returns `None` when the row is absent; database, table or read errors
  fall through to the file fallback.

### Limits ⚠️

- The redb commit and projection file write are not atomic: a file write failure
  after commit leaves the store and projection divergent.
- `Write` writes only the `Tile` table, not `Receipt`, and does not validate
  tile fields.
- The `Receipt` table is declared but no code in this crate opens it; receipts
  are written as digest files by `Splash::Run`.
- `Database` caches only one root per process; opening a different root replaces
  the cached entry, while `Arc` handles already returned stay valid.
- `Read` does not distinguish a missing row from a database failure or a missing
  projection file; it reads tile rows only and does not parse JSON or verify
  `Digest`.
- Path construction does not create directories, check path length or detect
  slug collisions; `Route` is joined verbatim without traversal checks.
- `Merge` compares full-string SHA-256 digests only; it does not canonicalize
  JSON or perform field-level merges.

---

## Role 🎭

The closed set of port roles and its stable string label.

### Files 📁

| Path                               | Role                                                      |
| ---------------------------------- | --------------------------------------------------------- |
| `Configuration/Source/Role.rs`     | `Enum`: `Surface`, `Boundary`, `Host`, `Capability`.      |
| `Configuration/Source/Role/Str.rs` | `Enum::Str(&self) -> &'static str`: PascalCase role name. |

### Contract 📜

`Surface` is what can be called, `Boundary` is where information crosses, `Host`
is where code runs, and `Capability` is what it needs from the OS. `Str` returns
the variant's PascalCase name.

### Limits ⚠️

- Pure label lookup; it does not parse role strings and has no
  `From`/deserialization here.

---

## Seep 💧

One traversal of a wire: a validated hop with transport, abilities, direction,
invariant flags, flow, depth and digest.

### Files 📁

| Path                                 | Role                                                                                      |
| ------------------------------------ | ----------------------------------------------------------------------------------------- |
| `Configuration/Source/Seep.rs`       | `Seep::Struct` data row.                                                                  |
| `Configuration/Source/Seep/Check.rs` | `Check::Fn(Fabric, From, To, Transport, Abilities, Flow, Depth) -> Result<Seep, String>`. |

### Data shapes 🧾

| Shape  | Fields                                                                                                                                                                                                                                                   |
| ------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Seep` | `ID: String`, `From: String`, `To: String`, `Transport: String`, `Abilities: Vec<String>`, `Direction: String`, `Lossless: bool`, `Idempotent: bool`, `Bounded: bool`, `Guarded: bool`, `SkipHost: bool`, `Flow: String`, `Depth: u16`, `Digest: String` |

### Contract 📜

- `Check::Fn` resolves `From` and `To` in the `Fabric`, checks `Fabric::Legal`
  for `Transport`, applies the role matrix and builds a `Seep` row.
- `ID` is `seep:<From>/<To>`. `Direction` is `event` when an ability is `Tee`,
  else `request`. `Bounded`, `Guarded` and `Lossless` are true; `Idempotent` and
  `SkipHost` are false.
- `Digest` is the SHA-256 seal over `ID|From|To|Transport|Flow|Depth`.

### Refusals ⛔

- `Unknown_Port` for an unknown endpoint.
- `Transport_Unavailable` for an illegal transport.
- `Not_Modelled` for `Capability` to `Capability`.
- `Capability_Needs_Host` for `Surface` to `Capability`.
- `Collapse_Only` for `Surface` to `Host`.

### Limits ⚠️

- Does not check for a `Wire` between the endpoints, validate ability names or
  enforce a depth bound.
- `Digest` excludes `Abilities`; the invariant flags are hardcoded and not
  derived from the inputs.
- `Seep` does not validate field values, enforce the recorded flags or compute
  its digest.

---

## Splash 🌊

The repository-agnostic process: `Diff` computes gap rows, `Promote` moves a
tile to `Active` with a receipt, and `Run` executes one full loop pass.

### Files 📁

| Path                                     | Role                                                                       |
| ---------------------------------------- | -------------------------------------------------------------------------- |
| `Configuration/Source/Splash.rs`         | Declaration file exposing `Diff`, `Promote` and `Run`.                     |
| `Configuration/Source/Splash/Diff.rs`    | `Fn(Declared, Observed, Tested, Implemented) -> Vec<Gap>`.                 |
| `Configuration/Source/Splash/Promote.rs` | `Fn(Tile, Evidence, By, Why) -> Result<(Wafer, Receipt), String>`.         |
| `Configuration/Source/Splash/Run.rs`     | `Fn(Fabric, Repository, Events) -> Result<Report, String>`; one full pass. |

### Data shapes 🧾

| Shape     | Fields                                                                                                     |
| --------- | ---------------------------------------------------------------------------------------------------------- |
| `Gap`     | `Port`, `Declared`, `Observed`, `Tested`, `Implemented`, `Class` (`mechanical` or `semantic`)              |
| `Receipt` | `ID`, `Tile`, `Event`, `By`, `Why`, `Before`, `After`, `Evidence`, `Digest`                                |
| `Report`  | `Tile`, `Active`, `Clone`, `Gap`, `Profile`, `Events`, `Receipt`, `Layer`, `Produced: Vec<Tile>`, `Digest` |

### Contract 📜

- `Diff::Fn` unions `Declared`, `Observed`, `Tested` and `Implemented` into a
  sorted set of port ids and emits one `Gap` row for each port absent from
  `Implemented` and present in at least one of `Declared`, `Observed` or
  `Tested`. Each row records the four membership flags; `Class` is `mechanical`
  for `Node/*` or `ExtHostRPC/*`, otherwise `semantic`.
- `Promote::Fn` clones the tile, applies `Bind` when `Observed` and `Activate`
  when `Bound`, appends `Evidence`, re-seals `Digest`, and returns the `Active`
  tile with a `Promote` receipt carrying `Before`/`After` states, `By`, `Why`,
  `Evidence`, id `receipt:<tile id>/<By>` and a SHA-256 digest over
  `ID|Tile|Event|Before|After|Why`.
- `Run::Fn` folds events into profiles, loads promoter rules, diffs declared
  `Surface` ports against observed event ports, and walks events. A re-entry
  (port present in its own `Stack`) creates a `Wafer::Clone` child at the stack
  count with maximum depth 8; otherwise a new `R3` wafer is observed and
  promoted to `Active` with a receipt when its rule class is `mechanical` or
  `passthrough`. When at least one wafer exists, it adds a fixed `Middleware`
  layer at precedence 5 and a `Guard` layer at precedence 10 to the first wafer,
  validates the chain, converts wafers to `Tile` rows, writes each tile through
  `Repository::Write`, writes each receipt digest to
  `Repository::Path::Receipt::Fn`, and returns the `Report` counts with a
  SHA-256 digest over `Tile|Active|Clone|Gap|Profile|Receipt`.

### Refusals ⛔

- `Run` refuses a layer precedence collision (`Precedence_Collision`), a
  conflicting tile write (`Digest_Conflict`), a clone depth over 8
  (`Depth_Exceeded`) and transition refusals from `Wafer::Transition`.
- `Promote` refuses a tile that cannot reach `Active` with `Promote_Refused`;
  transition refusals propagate unchanged.

### Limits ⚠️

- `Diff` classifies by hardcoded prefixes, not by `Promoter` rules; it does not
  emit rows for ports present only in `Implemented`.
- `Promote` accepts an already-`Active` tile as a no-op promotion; the receipt
  digest excludes `By` and `Evidence`; it does not persist the tile or receipt
  and does not validate `By`.
- `Run` writes receipt files containing only the receipt digest, not receipt
  JSON, and never writes the redb `Receipt` table.
- `Run` promotes only `mechanical` and `passthrough` classes; other classes stay
  `Observed`. The layer chain is fixed to the two hardcoded layers on the first
  wafer; gaps pass empty `Tested` and `Implemented` lists.
- Partial failure does not roll back tiles or receipts already written.
- `Report` does not validate counts; its `Digest` covers
  `Tile|Active|Clone|Gap|Profile|Receipt` and not `Events`, `Layer` or
  `Produced`.

---

## State 🔀

The closed set of sixteen tile states and its exact string parsing.

### Files 📁

| Path                                 | Role                                                               |
| ------------------------------------ | ------------------------------------------------------------------ |
| `Configuration/Source/State.rs`      | `Enum`: sixteen states.                                            |
| `Configuration/Source/State/Str.rs`  | `Enum::Str(&self) -> &'static str`: PascalCase state name.         |
| `Configuration/Source/State/From.rs` | `Enum::From(Text) -> Option<Enum>`: exact, case-sensitive parsing. |

### Contract 📜

`State::Enum` is `Unbound`, `Observed`, `Bound`, `Active`, `Retired`,
`Rollback`, `Proposed`, `Rejected`, `Blocked`, `Canary`, `Partial`, `Shadow`,
`Stale`, `Quarantined`, `Pinned` or `Archived`. `Str` returns the variant's
PascalCase name. `From` returns `Some` only for an exact state name and `None`
for any other string.

### Limits ⚠️

- Parsing is exact and case-sensitive; no serde implementation lives here.
- Does not validate state transitions; `Wafer::Transition` owns the state
  machine.

---

## Tile 🧱

The preserved port row: what lands in the repository. `Tile::From` converts a
development `Wafer` into a durable `Tile`.

### Files 📁

| Path                                | Role                                                                                                                                             |
| ----------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------ |
| `Configuration/Source/Tile.rs`      | `Tile::Struct`: `ID`, `Route`, `Surface`, `Provider`, `Handler`, `To`, `Via`, `State`, `Parent`, `Depth`, `Flow`, `Owner`, `Evidence`, `Digest`. |
| `Configuration/Source/Tile/From.rs` | `Fn(Wafer) -> Tile`: copies the durable fields and re-seals `Digest`.                                                                            |

### Data shapes 🧾

| Shape  | Fields                                                                                                                                                |
| ------ | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Tile` | `ID` (`<Route>/<Surface>`), `Route`, `Surface`, `Provider`, `Handler`, `To`, `Via`, `State`, `Parent`, `Depth`, `Flow`, `Owner`, `Evidence`, `Digest` |

### Contract 📜

`Tile::From::Fn` copies `ID`, `Route`, `Surface`, `Provider`, `Handler`, `To`,
`Via`, `State`, `Parent`, `Depth`, `Flow`, `Owner` and `Evidence` from the
source `Wafer`, and sets `Digest` to `Wafer::Transition::Digest_Of::Fn(Wafer)`.
The conversion is total.

### Limits ⚠️

- Does not validate or transition the row; the conversion is total.
- The durable row carries the same fields as the working row; persistence is
  owned by `Repository::Write`.

---

## VSCode 🧩

The `VS Code` repository adapter: parse the vendored tree into a `Fabric` and a
`Report` of counts. The parser itself lives in [Rest][Rest] ⛱️ (`Rest::Schema`);
[Water][Water] 💧 reaches it through the `Schema` re-export facade.

### Files 📁

| Path                                                  | Role                                                                                                     |
| ----------------------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| `Configuration/Source/VSCode.rs`                      | Declaration file exposing `Parse` and `Report`.                                                          |
| `Configuration/Source/VSCode/Parse.rs`                | `Fn(Repo) -> Result<Report, String>`: fact tables or OXC fallback; builds the `Fabric`.                  |
| `Configuration/Source/VSCode/Report.rs`               | `Report::Struct`: count fields, `Fabric` and `Protocol`.                                                 |
| `Configuration/Source/VSCode/Parse/Facts.rs`          | Locates `<Rest>/Generated/Fact/` by walking `Repo`'s ancestors; requires all three tables.               |
| `Configuration/Source/VSCode/Parse/Read_Fact.rs`      | Reads and decodes one declared fact table, naming the table on failure.                                  |
| `Configuration/Source/VSCode/Parse/Fallback.rs`       | Full OXC parse of `vscode.d.ts`, `extHost.protocol.ts`, `languageFeatures.ts` and `extHost.api.impl.ts`. |
| `Configuration/Source/VSCode/Parse/Protocol_Table.rs` | Deserialization view for `vscode-protocol.json`.                                                         |
| `Configuration/Source/VSCode/Parse/CountDirs.rs`      | Counts directories directly under a path.                                                                |

### Data shapes 🧾

| Shape    | Fields                                                                                                                                                                                                                                                                                           |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `Report` | `Namespaces`, `Declarations`, `Members`, `Shapes`, `DollarMethods`, `ProxyIdentifiers`, `RegisterMethods`, `Manifests`, `Commands`, `Languages`, `Grammars`, `Menus`, `Views`, `Configurations`, `ActivationEvents`, `WorkbenchContribs`, `EditorContribs`, `PlatformDirs`, `Fabric`, `Protocol` |

### Contract 📜

- `Parse::Fn` prefers [Rest][Rest] ⛱️'s declared fact tables under
  `<Rest>/Generated/Fact/` when `vscode-dts.json`, `vscode-protocol.json` and
  `vscode-schema.json` are all present. It reads those files instead of parsing
  `vscode.d.ts`, `extHost.protocol.ts`, `languageFeatures.ts` or
  `extHost.api.impl.ts`, and falls back to the OXC parse path when any of the
  three tables is absent.
- It locates the Land root by walking `Repo`'s ancestors for the fact directory;
  it never reads facts from a hard-coded checkout path.
- It builds `Port` and `Wire` rows for each `VSCodeAPI/<Namespace>/<Name>`
  surface and each `ExtHostRPC/<Shape>` surface, wired to
  `Boundary/RPCProtocol → Host/ExtHost → Capability/OS`, plus `Node/<builtin>`
  surfaces for the fixed builtin list.
- It produces one weave `R3` via `Fabric::Enumerate::Fn` with one technology
  selected per port (`JS`, else `Node`, else `Rust`, else `OS`).
- It always reads extension manifests (`extensions/*/package.json`) and feature
  directories from `Repo`; the declared fact tables do not carry them.
- `Report` holds the counts read from the fact tables or parsed from
  `vscode.d.ts` and `extHost.protocol.ts`, the extension manifests and the
  feature directories, plus the built `Fabric` and the protocol inventory.

### Refusals ⛔

- `Parse` refuses a missing `vscode.d.ts` or `extHost.protocol.ts` on the
  fallback path with the file label, and a present but unreadable or malformed
  fact table with the table name.
- It refuses an illegal weave from `Fabric::Enumerate`.

### Limits ⚠️

- The declared fact tables are generated at runtime by [Rest][Rest] ⛱️'s `facts`
  verb and may be absent; absence of any one of the three tables falls back to
  the full parse.
- `vscode-api.json` and `vscode-types.json` are not read here: the Dts
  inventory, protocol inventory and schema model carry the counts and the
  `languages` methods this adapter needs.
- Declaration and shape counts come from OXC AST nodes via
  `Schema::Schema::Inventory::{Dts, Protocol}::Struct` (or the same inventory
  serialized by [Rest][Rest] ⛱️); feature directories are only counted, not
  inspected.
- `Parse` reads `languageFeatures.ts` and `extHost.api.impl.ts` only when both
  exist; otherwise it returns an empty method list.

---

## Wafer 🍪

The development mechanism unit: the working row keyed `<Route>/<Surface>`, its
constructor, clone-on-re-entry rule and state machine.

### Files 📁

| Path                                                 | Role                                                                                                                                              |
| ---------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Configuration/Source/Wafer.rs`                      | `Wafer::Struct`: `ID`, `Route`, `Surface`, `Provider`, `Handler`, `To`, `Via`, `State`, `Parent`, `Depth`, `Flow`, `Owner`, `Evidence`, `Digest`. |
| `Configuration/Source/Wafer/New.rs`                  | `Struct::New(Route, Surface)`: `Unbound`, `Provider = "Upstream"`, `Via = "InProcess"`.                                                           |
| `Configuration/Source/Wafer/Clone.rs`                | `Fn(Base, Depth, Flow, MaxDepth)`: child chip `<Base.ID>@<Depth>`.                                                                                |
| `Configuration/Source/Wafer/Transition.rs`           | `Fn(Wafer, Event, Why) -> Result<Wafer, String>`: legal state transitions.                                                                        |
| `Configuration/Source/Wafer/Transition/Digest_Of.rs` | `Fn(Wafer) -> String`: seals identity, routing, state, owner and depth.                                                                           |

### Data shapes 🧾

| Shape   | Fields                                                                                                                                                                                  |
| ------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Wafer` | `ID` (`<Route>/<Surface>`), `Route`, `Surface`, `Provider`, `Handler`, `To`, `Via`, `State`, `Parent: Option<String>`, `Depth: u16`, `Flow`, `Owner`, `Evidence: Vec<String>`, `Digest` |

### Contract 📜

- `New::Fn` creates a row at `Unbound` with `Provider = "Upstream"`,
  `Via = "InProcess"`, zero `Depth` and empty `Parent`, `Flow`, `Handler`,
  `Owner` and `Evidence`, then seals `Digest` through
  `Wafer::Transition::Digest_Of::Fn`. `ID` is `<Route>/<Surface>`.
- `Clone::Fn` creates a child chip `<Base.ID>@<Depth>` with
  `Parent = Some(Base.ID)`, the supplied `Depth` and `Flow`, appends
  `Clone:<Base.ID>:<Flow>` to `Evidence` and re-seals `Digest`. It refuses
  `Depth == 0` or `Depth > MaxDepth` with `Depth_Exceeded`.
- `Transition::Fn` applies one legal transition, appends `<Event>:<Why>` to
  `Evidence` and re-seals `Digest`. The legal `(state, event) -> next` pairs are
  the table in [Architecture.md](./Architecture.md#tile-state-machine).
- `Digest_Of::Fn` seals `ID`, `Route`, `Surface`, `Provider`, `Handler`, `To`,
  `Via`, `State`, `Owner` and `Depth` through `Seal::Fn`; `Evidence`, `Parent`
  and `Flow` are not part of the seal.

### Refusals ⛔

- `Transition` refuses an illegal `(state, event)` pair with
  `Refused: <state> ...`.
- `Clone` refuses `Depth == 0` or `Depth > MaxDepth` with `Depth_Exceeded`.

### Limits ⚠️

- `New` does not validate `Route` or `Surface`.
- `Clone` copies every other field from `Base` unchanged; it does not transition
  the state or check that the port is already on the call stack.
- `Transition` does not validate `Event` or `Why` strings.
- `Digest_Of` covers only the listed fields; `Evidence`, `Parent` and `Flow` are
  outside the seal.

---

## Supporting Rows 📐

The top-level row and helper modules complete the crate. `Library.rs` declares
five category routers (`Model`, `Unit`, `Measure`, `Runtime`, `Interface`) and
re-exports every module at the crate root; `Binary.rs` is the binary entry;
`Model.rs`, `Unit.rs`, `Measure.rs`, `Runtime.rs` and `Interface.rs` are
declaration routers.

| Path                                | Role                                                                                                               |
| ----------------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| `Configuration/Source/Event.rs`     | `Event::Struct`: `Port`, `ArgsBytes`, `ResultBytes`, `DurationMS`, `Error`, `Flow`, `Stack`.                       |
| `Configuration/Source/Gap.rs`       | `Gap::Struct`: `Port`, `Declared`, `Observed`, `Tested`, `Implemented`, `Class`.                                   |
| `Configuration/Source/Receipt.rs`   | `Receipt::Struct`: `ID`, `Tile`, `Event`, `By`, `Why`, `Before`, `After`, `Evidence`, `Digest`.                    |
| `Configuration/Source/Report.rs`    | `Report::Struct`: `Tile`, `Active`, `Clone`, `Gap`, `Profile`, `Events`, `Receipt`, `Layer`, `Produced`, `Digest`. |
| `Configuration/Source/Seal.rs`      | `Fn(Text) -> String`: lowercase hex SHA-256 digest (64 characters).                                                |
| `Configuration/Source/Token.rs`     | Delegates tokenising and plural-tolerant comparison to `Lexical::Lexeme::Token`.                                   |
| `Configuration/Source/Target.rs`    | `Fn(Text) -> Vec<String>`: splits on `,`, preserving empty segments and whitespace.                                |
| `Configuration/Source/Example.rs`   | Miniature five-port demo: validates weave `R3`, checks a strand and a seep, runs `Splash::Run`.                    |
| `Configuration/Source/Library.rs`   | Crate root: routers, re-exports, `Version`; declares `Model`, `Unit`, `Measure`, `Runtime`, `Interface`.           |
| `Configuration/Source/Binary.rs`    | Binary entry: runs `CLI::Run::Fn`.                                                                                 |
| `Configuration/Source/Model.rs`     | Declaration router: `Atom`, `Fabric`, `Port`, `Role`, `Weave`, `Wire`.                                             |
| `Configuration/Source/Unit.rs`      | Declaration router: `Gap`, `Layer`, `LayerKind`, `Receipt`, `Seep`, `State`, `Tile`, `Wafer`.                      |
| `Configuration/Source/Measure.rs`   | Declaration router: `Event`, `Profile`, `Report`.                                                                  |
| `Configuration/Source/Runtime.rs`   | Declaration router: `Example`, `Node`, `Promoter`, `Repository`, `Splash`, `VSCode`.                               |
| `Configuration/Source/Interface.rs` | Declaration router: `CLI`, `Seal`, `Target`, `Token`.                                                              |

### Limits ⚠️

- `Event` does not validate `Port` against the `Fabric` or enforce that `Stack`
  is outermost-first; port matching happens in the diff step.
- `Gap` does not validate `Class` values or enforce consistency among the four
  flags.
- `Receipt` does not enforce append-only storage or uniqueness of `ID` and does
  not compute or verify `Digest`.
- `Report` does not validate counts; `Splash::Run` owns them.
- `Seal` does not canonicalize input and is unkeyed and not constant-time; it
  does not verify or compare digests.
- `Token` defines no logic of its own; the implementation lives once in the
  `Lexical` substrate crate.
- `Target` does not trim, validate or deduplicate entries; `""` yields one empty
  string and `"a,,b"` yields three entries.
- `Example` exercises only the hard-coded demo topology and five events; it does
  not validate arbitrary fabrics and does not clean or prepare `Root`.

---

## Gates 🚦

| Gate                  | Owner                                                                        | Condition / refusal                                                                                     |
| --------------------- | ---------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------- |
| Route gate            | `Coverage::Coverage::Gate::Check::Fn` / `Water Route`                        | Succeeds only when `route/gap`, `route/policyMissing` and `unmatched` are empty                         |
| RouteState check      | `Flow::RouteState::Check::Fn`                                                | Row/state/count consistency, corroboration evidence/counts and product boundary                         |
| Product boundary      | `Emit::Gate::Require::Fn` (retired)                                          | Ledger schema `RouteState/0.0.1`; every destination surface is a corroborated `ProductTile` with `Gate` |
| Emit validation       | `Emit::Emit::Fn` (retired)                                                   | `Map_Missing`, `Dictionary_Missing`, `Non_Schema_Surface`, `Override_Invalid`, `Protocol_Invalid`       |
| Emit determinism      | Historical `Water Emit --Check` (R22; retired)                               | Temporary emitted tree differs from the committed generated/override trees                              |
| Naming gate           | `Surface::Surface::Gate::Fn` (retired) / `Core::Surface::Name::Gate_All::Fn` | Emitted identifier or map row absent from the schema/dictionary, or not a valid Rust identifier         |
| Fabric weave gate     | `Fabric::Enumerate::Fn`                                                      | `Weave_Missing_Port`, `Weave_Unknown_Tech`, `Weave_Illegal_Wire`                                        |
| Layer chain gate      | `Layer::Chain::Fn::Fn`                                                       | `Precedence_Collision`                                                                                  |
| Seep hop gate         | `Seep::Check::Fn`                                                            | `Unknown_Port`, `Transport_Unavailable`, `Not_Modelled`, `Capability_Needs_Host`, `Collapse_Only`       |
| Repository merge gate | `Repository::Merge::Fn`                                                      | `Digest_Conflict` on differing digests                                                                  |
| Splash run gate       | `Splash::Run::Fn`                                                            | `Precedence_Collision`, `Digest_Conflict`, `Depth_Exceeded`, transition refusals                        |
| Wafer transition gate | `Wafer::Transition::Fn`                                                      | `Refused: <state> ...` on an illegal `(state, event)` pair                                              |
| VSCode parse gate     | `VSCode::Parse::Fn`                                                          | Missing source file, malformed fact table, illegal weave                                                |
| Selfcheck sweep       | `Flow::Selfcheck::Fn::Fn`                                                    | Thirteen gates; any `ok: false` fails the sweep and the CLI exits 1                                     |

The selfcheck gate names and order are: `coverage`, `route`, `route_state`,
`reverse`, `reverse_determinism`, `parity`, `parity_determinism`, `naming`,
`fixture_round_trip`, `fixture_determinism`, `policy`, `receipts`, `tests`.

> [!NOTE]
>
> Refusals are named error strings returned through `Result`. A failing
> selfcheck gate is data (`ok: false` with a detail) and the sweep continues.

---

## Related Documentation 📖

- [README.md](./README.md) - historical shape, source map, boundaries and
  commands
- [Architecture.md](./Architecture.md) - model, pipelines, generated trees and
  ownership boundaries
- [README.md](../../README.md) - [Water][Water] 💧 Element overview, integration
  and historical CLI reference
- `Emit/README.md` (retired) - historical emitted contract and override overlay;
  the Emit crate is deleted
- [Harness/README.md](../../Harness/README.md) - live server pipeline
- [Node/README.md](../../Node/README.md) - Node patch, build and provision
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
