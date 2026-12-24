//! # Emit::Summary: emitted Water route summary manifest
//!
//! ## Contract
//!
//! - `Reverse_Artifacts::Fn(<WaterDir>) -> Vec<String>`: derives the sorted
//!   reverse-pass artifact list relative to `WaterDir` from the reverse pass
//!   output: the `artifacts` array of `<WaterDir>/Reverse.json` when present,
//!   else the sorted `.rs` files under `<WaterDir>/Reverse/Mountain/Generated`.
//!   There is no literal artifact list here.
//! - `Document::Fn(<Selection>, <Artifacts>) -> Value`: renders the
//!   generator-emitted `Summary.json` manifest from the R2P2 route selection:
//!   the route counts `total`, `routes`, `combinations`, `combinationsValid`,
//!   `combinationsInvalid`, `profiles`, `overlays`, `valid`, `invalid` and
//!   `gate`, plus the reverse artifact list the caller derived from the reverse
//!   pass.
//! - `Source::Fn(<Selection>, <Artifacts>) -> String`: pretty JSON for
//!   `Summary.json`.
//! - `Write::Fn(<Dir>, <Selection>, <Artifacts>) -> Result<(), String>`:
//!   writes `<Dir>/Summary.json` through `Emit::Write` (mechanism: `Result`);
//!   `Emit` passes the resolved Water target directory so the manifest stays a
//!   Water-owned ledger.
//! - `MUST` keep the route counts pinned to the canonical `Routes.json`
//!   contract: `1175` total, `43` routes, `1080` combinations (`120` valid,
//!   `960` invalid), `39` profiles, `13` overlays, `176` valid, `961` invalid
//!   and `38` gate.
//! - `MUST` keep the reverse artifact list sorted and identical to the list the
//!   reverse pass returns for the canonical fixture schema; the checked-in
//!   `Emit/Summary.json` pins the 7 canonical paths.
//!
//! ## Limits
//!
//! - Counts are derived from `Route::Selection::Struct`; this module does not read the
//!   ledger or `Routes.json` itself.
//! - Emit does not run the reverse pass: `Reverse_Artifacts` reports the
//!   reverse output already present under `WaterDir` (ledger first, then
//!   generated stubs), so a directory with no reverse output reports an empty
//!   list.
//! - The checked-in `Emit/Summary.json` is the canonical emitted snapshot
//!   consumed by the route and reverse tests; `Emit::Fn` writes the same
//!   document shape into the resolved Water target directory with the reverse
//!   output present under `WaterDir`.

pub mod Document;

pub mod Manifest;

pub mod Reverse_Artifacts;

pub mod Source;

pub mod Write;
