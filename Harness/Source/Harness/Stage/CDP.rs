//! # Harness::Harness::Stage::CDP: filtered CDP and renderer events sidecar
//!
//! ## Contract
//!
//! - `Fn::Fn(Context, Events) -> Result<Value, String>`: filters
//!   `Events["drained"][*]["events"]` rows whose `Hosted::ProcessKind::Fn` is
//!   `CDP` or `Renderer` and emits `{counts, digest, events, port, targets,
//!   waterDir}`; `counts` carries the `cdp`, `renderer` and total `events`
//!   counts, `targets` are sorted and deduplicated, and `digest` is the SHA-256
//!   of the compact serialised `events` array.
//! - `Write::Fn(Context, Events) -> Result<Value, String>`: runs `Fn::Fn` and
//!   writes `<WaterDir>/Harness/CDP.json` through `Hosted::JSON::Write`.
//! - Refuses a malformed events document (missing `drained` or row arrays) with
//!   a path-prefixed error and an unwritable sidecar as `CDP_Write_Failed:
//!   <error>` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Reads the in-memory `Events::Fn::Fn` document; it does not attach a CDP
//!   socket or re-read `Harness/Events.json`.
//! - `events` rows are cloned verbatim and keep the drained order; only
//!   `targets` are sorted.

pub mod Fn;

pub mod Path;

pub mod Write;
