//! # Flow::RouteState: R2P2 route-state ledger and switch gate
//!
//! ## Contract
//!
//! - `Fn(WaterDir:&Path) -> Result<Value, String>`: resolves the target
//!   directory through `Hosted::File::ResolveMarked::Fn` (`WaterDir` when it holds
//!   `Coverage.json` / `RouteState.json`, otherwise `WaterDir/Target`), reads
//!   `Coverage.json` `route` (`declared`, `observed`, `policySkipped`,
//!   `unobservable`, `control`, `gap`, `policyMissing`, `unmatched`),
//!   `Policy.json` `surfaces[]`, optional `Unobservable.json` (`{Surface,
//!   Witness}` rows), optional `Corroboration.json` (`{Surface, Sources,
//!   Independent, Agree, Witness}` rows) and any existing `RouteState.json`
//!   (`promotions`, `demotions` and promoted `ProductTile` rows), and writes
//!   deterministic `RouteState.json`.
//! - `MUST` assign each surface exactly one state: `Observed` for route
//!   observed without corroboration, `Corroborated` for route observed with
//!   corroboration (`Independent && Agree` with non-empty `Sources` spanning at
//!   least two distinct known source lineages), `Gap` with classification
//!   `Disagreement` for route observed whose corroboration disagrees
//!   (`Agree:false`), `Classified` for route
//!   policySkipped/unobservable/control, `Gap` for route gap, `DriverCandidate`
//!   for route-declared candidates with no observation/classification and for
//!   Policy/Corroboration rows outside the route partition; never emits
//!   `ProductTile` automatically (`ProductTile` only via explicit `Promote`
//!   with `Corroborated && Gate`).
//! - `MUST` preserve an existing promoted `ProductTile` row when its surface is
//!   still corroborated (`Independent && Agree` with non-empty `Sources`
//!   spanning at least two distinct known lineages, route observed and not in
//!   route `gap`) and the existing row carries `Corroborated:true`,
//!   `Gate:true`, `Product:true` and a non-`DriverCandidate` `From`; carry
//!   forward existing `promotions` and `demotions`; refuse
//!   `ProductTile_Corroboration_Lost` when a previously promoted surface no
//!   longer satisfies corroboration/gate/not-gap, and refuse malformed existing
//!   ledgers or invalid promoted rows without rewriting the ledger. Unpromoted
//!   rows are never promoted here.
//! - `MUST` validate every `Corroboration.json` row (non-empty `Surface`,
//!   non-empty `Sources` of non-empty strings, boolean `Independent`/`Agree`,
//!   non-empty `Witness`, unique `Surface`) and refuse malformed rows,
//!   `Independent:true` with `Agree:false`, and `Independent:true` with fewer
//!   than two distinct known source lineages (same-family `Harness/Events.json`
//!   + `Replay.json` and `Policy.json` + `Unobservable.json` are rejected).
//! - `MUST` sort surfaces, states, classifications, witnesses, sources and
//!   lists deterministically and write `{schema, basis, inputs, counts, states,
//!   classifications, corroboration, witnesses, policyMissing, unmatched,
//!   surfaces, promotions, demotions}`.
//! - `Promote(From, To, Corroborated, Gate) -> Result<State, String>`:
//!   validates the switch; refuses `DriverCandidate -> ProductTile` and refuses
//!   `ProductTile` unless `Corroborated && Gate`; returns `To` on success.
//! - `Demote(From) -> Result<State, String>`: returns a row to `Gap` when its
//!   witness is stale; refuses `Gap`.
//! - `Check(WaterDir) -> Result<String, String>`: validates `RouteState.json`
//!   state/row/count consistency, classification witnesses, corroboration
//!   evidence (`Corroborated` rows carry independent agreeing sources spanning
//!   at least two distinct known lineages and a witness; `Independent:true`
//!   with `Agree:false` or fewer than two known lineages is refused;
//!   `Disagreement` rows are `Gap` with a witness) and the product boundary
//!   (only `ProductTile` rows carry `Product:true`, and only with corroboration
//!   and gate).
//! - `Emits_Product(State) -> bool`: true only for `ProductTile`.
//! - Refuses unreadable/malformed `Coverage.json`, malformed `Policy.json`,
//!   `Unobservable.json` or `Corroboration.json`, missing `route`, invalid
//!   unobservable/corroboration rows and unwritable `RouteState.json` as
//!   `Err(String)` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Corroboration is read only from an explicit `Corroboration.json` ledger;
//!   `Flow::Corroboration` derives that ledger from `Harness/Events.json`,
//!   `OracleExecution.json`, `Replay.json`, `Policy.json` and
//!   `Unobservable.json`, and `RouteState` does not derive rows itself. No row
//!   is promoted to `ProductTile` automatically; existing promoted rows are
//!   preserved only while corroboration/gate/not-gap still hold,
//!   `promotions`/`demotions` carry forward unchanged and `depth` is not
//!   recorded.
//! - `Policy.json`, `Unobservable.json`, `Corroboration.json` and a prior
//!   `RouteState.json` are optional inputs; their absence yields zero policy
//!   rows / zero witnesses / zero corroboration rows / zero promotions, never a
//!   silent `ProductTile`.
//! - Wired into the CLI `RouteState` verb and the `Selfcheck` `route_state`
//!   gate; `Selfcheck` validates the existing ledger with `Check` and never
//!   rebuilds or promotes rows.

pub mod State;

pub mod Switch;

pub(crate) mod Input;

mod Existing;

pub mod Fn;

pub mod Check;
