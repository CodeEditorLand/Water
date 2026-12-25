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
//!   writes `<Cocoon>/Configuration/Generated/MainContext.ts` and its
//!   `.Water_Emit.json` manifest, returning the number of files emitted.
//! - `MUST` gate every `MainContext` surface through `Gate::Require::Fn`
//!   (`ProductTile` only) before any write; a missing ledger refuses as
//!   `RouteState_Missing`, an invalid one as `RouteState_Invalid:<reason>`, and
//!   a non-product surface as `Emit refused: Non_Product_Surface: ...`.
//! - `MUST` classify every declared method deterministically as `Relay`
//!   (workbench-owned call forwarded to Mountain/Vine): `Relay` is the default
//!   for every declared method and `Upstream` remains a reserved table kind
//!   that is no longer emitted. Evidence is
//!   `observed:Harness/Events.json:<Surface>/$<m>` when the method pair is
//!   observed in `Harness/Events.json`, else
//!   `Rest:extHost.protocol:<Surface>/$<m>` (also used when `Events.json` is
//!   missing). `Native` replies are Cocoon's authored override
//!   (`NativeHandlers`) and are not emitted here.
//! - `MUST` emit `MainContextShapeRow`/`MainContextMethodRow` interfaces,
//!   `MAIN_CONTEXT_ROWS` (sorted by `Shape`, `Methods` sorted),
//!   `MAIN_CONTEXT_METHODS` (sorted by `Surface` then `Method`),
//!   `MAIN_CONTEXT_COUNT`, `METHOD_COUNT`, `RELAY_COUNT`, `UPSTREAM_COUNT`,
//!   `DIGEST` (SHA-256 of the canonical method rows `Surface\tMethod\tKind\t
//!   Evidence\n`), `Find_Shape(Surface)` and `Find_Method(Surface, Method)` by
//!   composing typed row values into the authored `MainContext.ts` skeleton
//!   through the TypeScript `Read -> Compose -> Validate -> Render -> Diff`
//!   machine; OXC AST codegen owns the row layout, and the interfaces and the
//!   two lookup maps stay authored skeleton text and are never string-spliced.
//! - `MUST` write a sorted `.Water_Emit.json` manifest and remove stale files
//!   recorded in the previous manifest while preserving non-manifest files.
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
//! - The committed `Element/Cocoon/Configuration/Generated/MainContext.ts`
//!   predates the OXC row layout: the arrays expand to one object per line with
//!   one property per line and no trailing commas (and a `Methods` array with
//!   more than two entries expands the same way). A `Water Emit` run is the
//!   regeneration follow-up; `Emit` tests compare the emitted bytes with the
//!   renderer, not with the committed file.
//!
//! Because: Cocoon's `MainContext` identifier/method set and Water-owned
//! classification must come from Water's ledgers, not a hand-written table.
//!
//! Declares `Classify`, `Manifest`, `Product`, `Protocol`, `Row`, `Source`,
//! `Surfaces` and `Write_Cocoon`; each leaf owns its item.

pub mod Classify;

pub mod Manifest;

pub mod Product;

pub mod Protocol;

pub mod Row;

pub mod Source;

pub mod Surfaces;

pub mod Write_Cocoon;
