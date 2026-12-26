//! # Emit::Gate: product-boundary gate for emitted rows
//!
//! ## Contract
//!
//! - `Require::Fn(<WaterDir>, <Surfaces>) -> Result<Report::Struct, String>`:
//!   reads the R2P2 ledger at `<WaterDir>/RouteState.json` (or
//!   `<WaterDir>/Target/RouteState.json`), validates its product boundary, and
//!   refuses any requested surface that is not `ProductTile` before any
//!   generated tree is written.
//! - `MUST` require `schema = "RouteState/0.0.1"`, `states.ProductTile` (sorted
//!   unique surface list) and `surfaces[]` rows with `Surface`, `State`,
//!   `From`, `Corroborated`, `Gate` and `Product`; a `ProductTile` row `MUST`
//!   have `Product: true`, `Corroborated: true`, `Gate: true` and `From` other
//!   than `DriverCandidate`; `states.ProductTile` `MUST` match the rows, and
//!   `counts.ProductTile` / `counts.total` `MUST` match when present.
//! - `MUST` refuse a missing or wrong-typed row field as
//!   `RouteState_Invalid:<field>` (text fields) or
//!   `RouteState_Invalid:<field>:<surface>` (booleans) rather than coercing it
//!   to a default; `From: null` stays accepted on non-product rows because
//!   `Flow::RouteState` emits it for `DriverCandidate`.
//! - Refuses a missing ledger as `RouteState_Missing`, a malformed or
//!   inconsistent ledger as `RouteState_Invalid:<reason>`, and any non-product
//!   row as `Emit refused: Non_Product_Surface: total=<n> product=<n>
//!   refused=<n> sample=<first five sorted surfaces>` (mechanism: `Result`).
//! - `Report::Struct` exposes the requested `Total`, `Product` and `Refused`
//!   counts, the sorted `Sample` of refused surfaces, and the ledger
//!   `Ledger_Total` / `Ledger_ProductTile` counts.
//! - `Product_Tiles::Fn(<WaterDir>) -> Result<BBTreeSet<String>, String>`:
//!   validates the ledger with the same rules and returns the sorted
//!   `ProductTile` set so emitters can filter source-derived rows to product
//!   surfaces before asking `Require` to gate them.
//!
//! ## Limits
//!
//! - Reads the ledger independently instead of depending on `Flow::RouteState`
//!   because `Flow` already depends on `Emit`; the accepted shape mirrors
//!   `Flow::RouteState` (`schema: RouteState/0.0.1`).
//! - Does not promote or demote rows; promotion requires corroboration and the
//!   route gate in `Flow::RouteState`. `Require` still refuses any requested
//!   surface that is not `ProductTile`; emitters filter rows to `Product_Tiles`
//!   before requesting the gate.
//!
//! Because: the product plane must never emit a source-derived candidate row;
//! the explicit R2P2 switch is the only place research and product meet.

pub mod Product_Tiles;

mod Read_Ledger;

pub mod Report;

pub mod Require;

mod Row_Text;

mod Schema;

mod States;
