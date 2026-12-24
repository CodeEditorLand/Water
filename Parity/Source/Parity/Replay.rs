//! # Parity::Parity::Replay: replay recorded args into contract handlers
//!
//! ## Contract
//!
//! - `Fn::Fn(WaterDir, Events) -> Result<Value, String>`: replays every
//!   recorded non-error call that carries a non-empty `Args` sample through the
//!   generated contract handler selected by
//!   `<WaterDir>/Mountain/Configuration/Generated/Water/Surfaces.rs`
//!   (`Provider` column; missing file or row defaults to `Passthrough`)
//!   overlaid by `<WaterDir>/Mountain/Configuration/Override/Water/Surfaces.rs`
//!   (`SURFACES` rows win by `Surface`, mirroring Mountain's `Water_Override`
//!   precedence; the `NATIVE` handler table comes from Generated), compares the
//!   replayed outcome with the recorded `Result`, and returns
//!   `{basis:"recorded_samples_vs_generated_native_table",
//!   counts:{args,match,mismatch,expected,skipped,skipped_args, skipped_error},
//!   classes:{Class:count}, diffs:[{Args,Class,Expected,Provider,Recorded,
//!   Replayed,Surface}]}` with diffs sorted and unique. `Parity::Fn::Fn` writes
//!   this value as `<WaterDir>/Replay.json`, separate from `Parity.json`.
//! - `MUST` replay `Native` through the generated `NATIVE` handler table in
//!   `Surfaces.rs` keyed by `(Surface, Args)`: a single recorded result replays
//!   to `Ok(result)`; an ambiguous entry (conflicting results) replays to
//!   `Err("Native_Ambiguous")`; a missing entry replays to
//!   `Err("Native_Miss")`. When a `Native` surface has no generated table
//!   entries, replay falls back to the deterministic recorded-result index
//!   `(Surface, Args) -> Result` with the same single/ambiguous/missing rules.
//!   `Discard` replays to `Ok("")`. `Relay` replays to
//!   `Err("Relay:<Surface>")`. `Passthrough` and any other provider replay to
//!   `Err("Passthrough:<Surface>")`.
//! - `MUST` overlay the authored `Override/Water/Surfaces.rs` provider rows on
//!   the generated provider map (override wins by `Surface`) so replay matches
//!   Mountain's `Water_Override` dispatch; `NATIVE` entries are read only from
//!   the generated table.
//! - `MUST` count rows without `Args` and recorded error rows as `skipped`, and
//!   count replayed rows as `args` = `match` + `mismatch`. `skipped_error` and
//!   `skipped_args` split `skipped` into recorded error rows and rows with an
//!   empty `Args` sample; `expected` counts mismatches whose `Class` is
//!   `Provider_Passthrough` or `Provider_Relay` (provider boundary outcomes,
//!   not model matches), and `classes` maps each diff `Class`
//!   (`Provider_Passthrough`, `Provider_Relay`, `Provider_Discard`,
//!   `Native_Mismatch`, `Native_Miss`, `Native_Ambiguous`) to its mismatch
//!   count. Mismatches are never promoted to matches.
//! - Refuses a malformed generated or override `Surfaces.rs` (mechanism:
//!   `Result` naming the path).
//!
//! ## Limits
//!
//! - The handler replay is a model of the generated `Contract::Registry`
//!   dispatch, not a Rust call into the emitted crate.
//! - Only the bounded `Args`/`Result` text samples are compared; byte sizes and
//!   durations are ignored.

#[path = "Replay/Contract.rs"]
pub mod Contract;

#[path = "Replay/Diff_Class.rs"]
pub mod Diff_Class;

#[path = "Replay/Diff_Expected.rs"]
pub mod Diff_Expected;

#[path = "Replay/Fn.rs"]
pub mod Fn;

#[path = "Replay/Read_Surfaces.rs"]
pub mod Read_Surfaces;

#[path = "Replay/Replay_One.rs"]
pub mod Replay_One;

#[path = "Replay/String_Lit.rs"]
pub mod String_Lit;

#[path = "Replay/Surfaces_Of.rs"]
pub mod Surfaces_Of;
