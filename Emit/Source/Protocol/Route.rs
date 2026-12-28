//! # Emit::Route: emit Mountain's product route record table
//!
//! ## Contract
//!
//! - `Read::Fn(<WaterDir>) -> Result<Selection::Struct, String>`: reads
//!   `<WaterDir>/RouteState.json` (or `<WaterDir>/Target/RouteState.json`),
//!   validates the optional `routes` section and selects only product/valid
//!   route rows (`Status = Valid` with `State = ProductTile` or
//!   `DriverCandidate`), refusing a `ProductTile` row whose status is not
//!   `Valid` as `RouteState_Invalid:route_product_invalid:<ID>`.
//! - `Selection::Struct` also records the full ledger summary counts (`Total`,
//!   `Invalid`, `Routes`, `Combinations`, `Combinations_Valid`,
//!   `Combinations_Invalid`, `Profiles`, `Overlays`, `Valid` and `Gate`) so
//!   consumers read the route counts from the typed selection without
//!   re-reading the ledger.
//! - `MUST` preserve the invalid combination invariant reasons in sorted
//!   `Invariants` and keep every selected row sorted by `ID`.
//! - `Mountain_Source::Fn(<Selection::Struct>) -> String`: renders
//!   `Configuration/Generated/Water/Route.rs` with a `Row` struct, `ROUTES`,
//!   `INVARIANTS`, `COUNT`, `TOTAL_COUNT`, `INVALID_COUNT`, `DIGEST` and
//!   `Find(ID)`.
//! - An absent/empty `routes` section yields an empty selection so existing
//!   fixture trees without route rows emit no `Route.rs` and keep their exact
//!   file counts.
//! - Refuses a missing/malformed ledger or malformed route row as
//!   `RouteState_Missing` / `RouteState_Invalid:<reason>` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Reads only `RouteState.json`; `Policy.json`/`Routes.json` are not read.
//! - Does not promote or reclassify route rows; `Flow::RouteState` owns the
//!   route states and `Flow::RouteRecord` owns `Routes.json`.
//!
//! Declares `Digest`, `Empty`, `Ledger_Path`, `Mountain_Source`, `Read`, `Row`,
//! `Selection` and `Text`; each leaf owns its item.

pub mod Digest;

pub mod Empty;

pub mod Ledger_Path;

pub mod Mountain_Source;

pub mod Read;

pub mod Row;

pub mod Selection;

pub mod Text;
