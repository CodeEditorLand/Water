//! # Parity::Parity::Differential: seeded differential fuzz receipt
//!
//! ## Contract
//!
//! - `Fn::Fn(WaterDir, Parity_Counts) -> Result<Value, String>`: replays a
//!   deterministic, seeded sample of the recorded event rows against both the
//!   upstream recorded outcome (`Result`, `Error`, `Stack`, `Flow`) and the
//!   generated tile dispatch model in
//!   `<WaterDir>/Mountain/Configuration/Generated/Water/Surfaces.rs` overlaid
//!   with `<WaterDir>/Mountain/Configuration/Override/Water/Surfaces.rs`
//!   provider rows (override wins by `Surface`), diffs results, errors and
//!   chains, and writes `<WaterDir>/receipts/Differential.json`.
//! - `MUST` use the fixed deterministic seed set `Contract::Seeds::Const` and a
//!   deterministic xorshift sampler so two runs are byte-identical and no
//!   timestamps are emitted.
//! - `MUST` include the policy strategy/effect counts when `Policy.json` is
//!   present and the parity counts supplied by `Parity::Fn::Fn`, plus the
//!   SHA-256 digests of the events, policy, generated `Surfaces.rs`, override
//!   `Surfaces.rs` and `Parity.json` inputs that exist.
//! - `MUST` emit `seed` metadata (`fixed`, `primary`, `sample`), sorted
//!   per-seed `seeds` records with a SHA-256 `digest` of that seed's sampled
//!   cases, and sorted `cases` records `{ArgsDigest,Digest,Kinds,Match,Seed,
//!   Surface,TileDigest,UpstreamDigest}` plus `counts.cases` and
//!   `digests.cases` (SHA-256 of the canonical `cases` JSON).
//! - `MUST` record the exact `gap` (`feasible: false`) when the live
//!   upstream-vs-tiles run is not performed: upstream is the recorded events
//!   file and tiles are the generated `Surfaces.rs` dispatch model with
//!   `Override/Water/Surfaces.rs` provider rows overlaid.
//! - `MUST` classify each diff as expected when its `Flow` is an expected probe
//!   failure (`Expected_Flow::Fn`), and record `Class` as `Expected_Failure`
//!   for an expected diff, `Missing_Surface` when `Surfaces.rs` has no row for
//!   the surface, `Chain_Stack_Head` when the recorded stack head differs from
//!   the surface, otherwise the row provider cause (`Provider_Passthrough`,
//!   `Provider_Relay`, `Provider_Discard`, `Native_Mismatch` or
//!   `Provider_Unknown`). `classes` maps each `Class` to its diff count; a diff
//!   is never promoted to a match.
//! - Refuses a malformed events file, policy file, generated `Surfaces.rs` or
//!   override `Surfaces.rs` (mechanism: `Result` naming the path).
//!
//! ## Limits
//!
//! - The generated tile side is the `Surfaces.rs` dispatch model, not a call
//!   into the emitted Rust crate.
//! - Chains compare the recorded call stack head and generated tile route; they
//!   do not replay nested stack frames.
//! - The receipt is a deterministic differential over recorded replay outcomes,
//!   not a live run of VS Code upstream; `gap` records that exact boundary.

#[path = "Differential/Case.rs"]
pub mod Case;

#[path = "Differential/Classify.rs"]
pub mod Classify;

#[path = "Differential/Contract.rs"]
pub mod Contract;

#[path = "Differential/Fn.rs"]
pub mod Fn;

#[path = "Differential/Input.rs"]
pub mod Input;

#[path = "Differential/Sample.rs"]
pub mod Sample;
