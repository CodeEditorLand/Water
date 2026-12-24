//! # Reverse::Reverse: observed-to-schema normalization and Mountain stubs
//!
//! ## Contract
//!
//! - `Fn::Fn(<WaterDir>) -> Result<Value, String>`: reads
//!   `<WaterDir>/Schema.json`, `<WaterDir>/Dictionary.json` surfaces, the
//!   drained events (`<WaterDir>/Harness/Events.json`, else
//!   `<WaterDir>/Events.json`) and `<WaterDir>/Map/Mountain.json`; normalizes
//!   every observed `Port` 1:1 against schema declared names first and
//!   dictionary-only surfaces second; writes `<WaterDir>/Reverse.json`; writes
//!   one Mountain stub per declared schema surface under
//!   `<WaterDir>/Reverse/Mountain/Generated/`; returns the written JSON value.
//! - `Artifact::Artifacts_Of::Fn(<Surfaces>) -> Vec<String>`: owns the sorted
//!   reverse artifact path list relative to `WaterDir`: one stub path per
//!   declared surface plus `Module.rs` and `Matrix.rs`. `Fn::Fn` reports
//!   exactly this list under `Reverse.json` `artifacts`, so consumers derive
//!   the artifact paths from the reverse pass instead of keeping their own
//!   literal.
//! - `MUST` normalize exactly: a `Port` equals a declared surface verbatim, or
//!   its final `/`-separated segment does
//!   (`VSCodeAPI/languages/registerHoverProvider` normalizes to
//!   `registerHoverProvider`); no case folding, token overlap or fuzzy
//!   matching.
//! - `MUST` exclude dictionary surfaces whose final `/` segment names a schema
//!   callable method from the declared union and report them separately as
//!   `aliases`.
//! - `MUST` write `Reverse.json` with exactly the keys `aliases`, `artifacts`,
//!   `counts`, `declared_only`, `dictionary_only`, `observed` and `unmatched`.
//! - `MUST` clear `Reverse/Mountain/Generated` before writing so stale stubs
//!   never survive a rename.
//! - `MUST` emit each stub with `quote`/`proc-macro2` and format it with
//!   `prettyplease`: `SURFACE` and `STATUS` consts, a trait named by the exact
//!   surface name, and its impl for the shared `Surface` marker; plus
//!   `Module.rs` (module index) and `Matrix.rs` (`(surface, status)` table).
//! - Refuses a missing or malformed `Schema.json` (mechanism: `Result` naming
//!   the path).
//! - Refuses a missing, empty or malformed `Dictionary.json` (mechanism:
//!   `Result` with `Dictionary_Missing` or the path).
//! - Refuses a missing map (`Map_Missing`), a map without a `files` array, or a
//!   missing events file (`Events_Missing`) (mechanism: `Result` naming the
//!   path).
//! - Refuses an event row without a string `Port` or with an empty one, and an
//!   events file that is not an array of rows (mechanism: `Result` naming the
//!   event index or path).
//! - Refuses any emitted identifier absent from the schema symbols or
//!   dictionary surfaces, or not a valid Rust identifier (mechanism: `Result`
//!   listing every violation, `Naming gate refused: ...`).
//! - Refuses generated source that does not parse as Rust (mechanism: `Result`
//!   from `Emit::Render::Fn`).
//!
//! ## Limits
//!
//! - Dictionary-only surfaces are declared for normalization but get no stub;
//!   they are listed under `dictionary_only`.
//! - Per-surface stub status (`observed`, `emitted`, `declared_only`) is
//!   schema-scoped and prefers `observed` over `emitted`.
//! - `counts.observed` and `counts.emitted` count the normalized union;
//!   `counts.schema_observed`, `counts.dictionary_observed` and
//!   `counts.declared_only` break it down by scope.
//! - Fuzzy and `none` map rows are gap rows and are not emitted.
//! - Unmatched observed ports are kept verbatim under `unmatched` and never
//!   become artifacts.
//! - Stub traits and modules are named by the exact surface name, so a surface
//!   that is not a valid Rust identifier is refused rather than escaped.

pub mod Artifact;

pub mod Contract;

pub mod Emit;

pub mod Fn;

pub mod Input;
