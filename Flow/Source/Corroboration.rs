//! # Flow::Corroboration: deterministic corroboration ledger generator
//!
//! ## Contract
//!
//! - `Fn(WaterDir:&Path) -> Result<Value, String>`: resolves the target
//!   directory (`WaterDir` when it holds `Coverage.json`, otherwise
//!   `WaterDir/Target`), reads `Coverage.json` `route/observed`, `Policy.json`
//!   `surfaces[]` (`Surface`, `Reason`, `Evidence`), optional
//!   `Unobservable.json` (`{Surface, Witness}` rows), the observed events
//!   ledger (`Harness/Events.json`, else `Events.json`), optional
//!   `OracleExecution.json` `cases[]` and optional `Replay.json` `diffs[]`, and
//!   writes deterministic `Corroboration.json` as an array of rows `{Surface,
//!   Sources, Independent, Agree, Witness}`.
//! - `MUST` derive `Sources` per route-observed surface from the declared
//!   source families (`Hosted::SourceFamily`): `Harness/Events.json` (Probe)
//!   when an event `Port` names the surface; `Replay.json` (Replay, collapsed
//!   into Probe lineage) when a replay `diff` names the surface;
//!   `OracleExecution.json` (Oracle) when a normalized `case` suite or
//!   test-file stem equals the normalized surface leaf (case-insensitive,
//!   `Shape` removed); `Policy.json` (Static) when a Policy row has a non-empty
//!   `Reason`/`Evidence`; `Unobservable.json` (Static) when an unobservable row
//!   has a non-empty `Witness`.
//! - `MUST` set `Agree` to `true` and `Independent` to `true` only when `Agree`
//!   is true and `Sources` span at least two distinct known lineages
//!   (`Hosted::SourceFamily::Independent::Fn`); same-family
//!   `Harness/Events.json` + `Replay.json` and `Policy.json` +
//!   `Unobservable.json` are never independent.
//! - `MUST` emit one row for every route-observed surface with at least one
//!   known source and omit observed surfaces with no source; `Witness` is the
//!   Policy `Reason` (or first `Evidence` entry), else the Unobservable
//!   `Witness`, else `sources agree: <sorted sources>`.
//! - `MUST` sort rows by `Surface` and `Sources` deterministically and write
//!   the array through `Hosted::JSON::Write`.
//! - `Rows_Of(WaterDir, Target) -> Result<(BBTreeMap<String, Row>, bool),
//!   String>`: reads and validates an existing `Corroboration.json` (target
//!   directory first, then Water root) for consumers such as `Flow::Promotion`;
//!   malformed rows, empty sources, duplicate surfaces, `Independent:true` with
//!   `Agree:false`, and `Independent:true` with fewer than two known lineages
//!   are refused.
//! - Refuses a missing or malformed `Coverage.json` / `route/observed`, a
//!   malformed `Policy.json` / `Unobservable.json` / `OracleExecution.json` /
//!   `Replay.json`, missing events, malformed `Corroboration.json` rows or an
//!   unwritable `Corroboration.json` as `Err(String)` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The generator reads the route partition produced by `Coverage::Fn`; it
//!   does not re-normalize event ports itself.
//! - Oracle mapping is deterministic string matching (suite/test-file stem to
//!   surface leaf); it does not infer semantic test-to-surface coverage.
//! - Missing `Policy.json` leaves rows with their remaining sources; a surface
//!   with no remaining source is omitted, and a fully empty ledger is not an
//!   error.
//! - No row is promoted to `ProductTile` here; promotion is explicit in
//!   `Flow::Promotion`.

pub mod Row;

mod Target;

mod Read;

pub mod Rows_Of;

pub mod Fn;
