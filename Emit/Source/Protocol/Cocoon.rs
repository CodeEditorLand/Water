//! # Emit::Cocoon: Cocoon's typed MainContext protocol table
//!
//! ## Contract
//!
//! - `Surfaces::Fn(<WaterDir>) -> Result<Vec<String>, String>`: reads
//!   `<WaterDir>/Protocol.json` and returns the sorted `ExtHostRPC/<Shape>`
//!   surfaces so `Emit::Fn` can gate every Cocoon surface before any write.
//! - `Write_Cocoon::Fn(<Cocoon>, <WaterDir>) -> Result<usize, String>`: reads
//!   `<WaterDir>/Protocol.json` (`proxyOrder` 89 `MainContext` identifiers and
//!   `shapeMethods` 565 `$` methods over them), `<WaterDir>/Policy.json` (one
//!   row per `ExtHostRPC/<Shape>` surface with `Reason`, `Witness`,
//!   `Evidence`), `<WaterDir>/Harness/Events.json` (optional observed
//!   `ExtHostRPC/MainThread*` ports; a missing file means no observations) and
//!   `<WaterDir>/RouteState.json` (or `<WaterDir>/Target/RouteState.json`;
//!   per-surface `State`, `Corroborated`, `Product` and `Corroboration`), then
//!   writes `<Cocoon>/Configuration/Generated/MainContext.ts` and records its
//!   emitted file set as typed `Store::Derived::Kind::WaterEmitState` rows
//!   (tree `Element/Cocoon/Configuration/Generated`, producer `Water.Emit.Cocoon`),
//!   returning the number of files emitted.
//! - `MUST` gate every `MainContext` surface through `Gate::Require::Fn`
//!   (`ProductTile` only) before any write; a missing ledger refuses as
//!   `RouteState_Missing`, an invalid one as `RouteState_Invalid:<reason>`, and
//!   a non-product surface as `Emit refused: Non_Product_Surface: ...`.
//! - `MUST` compute `DIGEST` over every declared method classified
//!   deterministically as `Relay` (workbench-owned call forwarded to
//!   Mountain/Vine): `Relay` is the default for every declared method and
//!   `Upstream` remains a reserved table kind that is no longer emitted.
//!   Evidence is `observed:Harness/Events.json:<Surface>/$<m>` when the method
//!   pair is observed in `Harness/Events.json`, else
//!   `Rest:extHost.protocol:<Surface>/$<m>` (also used when `Events.json` is
//!   missing); Water emits the observed keys in `MAIN_CONTEXT_OBSERVED` and
//!   Cocoon's inventory derives the same evidence from them. `Native` replies
//!   are Cocoon's authored override (`NativeHandlers`) and are not emitted
//!   here.
//! - `MUST` emit only the facts the generated
//!   `Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts`
//!   `MainThreadMethodRows` table does not own: the
//!   `MainContextShapeMetadataRow` interface, `MAIN_CONTEXT_SHAPE_ROWS` (sorted
//!   by `Shape`, one `Corroborated`/`Product`/`Shape`/`State`/`Surface`
//!   metadata row per declared shape), `MAIN_CONTEXT_OBSERVED` (sorted observed
//!   `ExtHostRPC/<Shape>/$<method>` keys) and `DIGEST` (SHA-256 of the
//!   canonical method rows `Surface\tMethod\tKind\tEvidence\n`). It `MUST NOT`
//!   emit `MAIN_CONTEXT_METHODS`, per-shape `Methods`/`Relay`/`Upstream`
//!   counts, `MAIN_CONTEXT_COUNT`/`METHOD_COUNT`/`RELAY_COUNT`/
//!   `UPSTREAM_COUNT`, `Find_Shape` or `Find_Method`: `MainThreadProtocol.ts`
//!   is the sole method/ownership/wire inventory and Cocoon's authored
//!   `Source/Protocol/MainContext/Inventory.ts` derives the method rows,
//!   per-shape methods, counts and lookup maps from it at module load. Water
//!   composes the emitted typed values into the authored `MainContext.ts`
//!   skeleton through the TypeScript `Read -> Compose -> Validate -> Render ->
//!   Diff` machine; OXC AST codegen owns the row layout, and the interface and
//!   metadata variables stay authored skeleton text and are never
//!   string-spliced.
//! - `MUST` record the emitted file set as typed
//!   `Store::Derived::Kind::WaterEmitState` rows and remove stale files
//!   recorded in the previous typed rows while preserving unrecorded files.
//! - Refuses a missing/malformed `Protocol.json`, `Policy.json` or
//!   `RouteState.json` and a malformed `Harness/Events.json` as
//!   `<Name>_Missing` / `<Name>_Invalid:<reason>` (mechanism: `Result`); a
//!   missing `Harness/Events.json` is treated as no observations.
//!
//! ## Limits
//!
//! - Classifies only declared `ExtHostRPC/MainThread*` protocol methods; it
//!   does not read Cocoon source or author `Native` replies.
//! - Does not typecheck TypeScript itself; the `tsrs` validation gate and
//!   Cocoon's own `tsconfig.check` verify the table.
//! - Water does not join the emitted shape metadata or observed keys with
//!   `MainThreadMethodRows`; that derivation lives in Cocoon's
//!   `Source/Protocol/MainContext/Inventory.ts` and is verified by Cocoon's
//!   `Test/MainContext.test.ts` drift gate.
//!
//! Because: Cocoon's `MainContext` identifier/method set and Water-owned
//! classification must come from Water's ledgers, not a hand-written table.
//!
//! Declares `Classify`, `Product`, `Protocol`, `Row`, `Source`, `Surfaces` and
//! `Write_Cocoon`; each leaf owns its item.

pub mod Classify;

pub mod Product;

pub mod Protocol;

pub mod Row;

pub mod Source;

pub mod Surfaces;

pub mod Write_Cocoon;
