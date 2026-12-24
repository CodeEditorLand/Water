//! # Parity::Parity: replay parity classification and receipts
//!
//! ## Contract
//!
//! - `Fn::Fn(WaterDir) -> Result<Value, String>`: replays the recorded harness
//!   events against the declared surface set, writes `<WaterDir>/Parity.json`,
//!   writes the recorded replay as `<WaterDir>/Replay.json`, writes a
//!   deterministic receipt under `<WaterDir>/receipts/Parity.json`, and returns
//!   the written parity JSON value.
//! - `MUST` take the declared surface union as schema callable methods
//!   (interface methods and namespace methods) union distinct dictionary
//!   surfaces; a dictionary surface whose final `/` segment names a schema
//!   callable method (for example `VSCodeAPI/languages/registerHoverProvider`
//!   for `registerHoverProvider`) is an alias of that method and is excluded
//!   from declared/observed/unexercised and reported as `aliases`; interface
//!   fields are registry slots, excluded from declared/observed/unexercised and
//!   counted as `fields`.
//! - `MUST` require a Reverse stub under
//!   `<WaterDir>/Reverse/Mountain/Generated` for every schema-declared surface
//!   (including interface fields), with a `SURFACE` const matching its file
//!   stem, and accept no stub naming a surface outside the schema or
//!   dictionary.
//! - `MUST` classify each declared surface using exact schema-first
//!   normalization (verbatim port or final `/` segment, schema symbols before
//!   dictionary surfaces, via `Core::Surface::Name::Normalize_Preferred::Fn`),
//!   with the
//!   Coverage canonical-port mapping as fallback for observed gRPC ports
//!   (`ExtHostRPC/<numeric id>/$method` -> `ExtHostRPC/<proxyOrder[Index]>`,
//!   `ExtHostRPC/MainThread<X>/$method` -> `ExtHostRPC/MainThread<X>Shape`,
//!   `ExtHostRPC/<context>/$method` -> the single shape declaring `$method`,
//!   via `Coverage::Coverage::Port::{Canonical_Port, Canonical_Port_By_Method}::Fn`
//!   and
//!   `Protocol.json` `proxyOrder`/`shapeMethods`): `unexercised` when no event
//!   was recorded, `observed` when at least one was, and `match` / `expected` /
//!   `mismatch` through `Classify::Fn` - a real mismatch is any event with
//!   `Error: true` whose `Flow` is not an expected failure (`fuzz/fail`,
//!   `ui/fail`, `synthetic/fail`, or any `Flow` containing `/fail`), or
//!   duplicate call records for the same surface and `ArgsBytes` that disagree
//!   on `ResultBytes`; a surface with no real mismatch but at least one
//!   expected failure is `expected`.
//! - `MUST` emit `<WaterDir>/Parity.json` as `{aliases:[], candidate,
//!   counts:{declared,aliases,fields,observed,
//!   unexercised,match,expected,mismatch}, expected:[], feasible, independent,
//!   match:[], mismatch:[], proven, reference, status, unexercised:[]}` with
//!   every list sorted and unique and no `replay` block; `reference` names the
//!   pinned VS Code reference, `candidate` names the emitted Rust candidate,
//!   `independent` and `feasible` record whether an independent comparison was
//!   performed, `proven` is `independent && feasible`, and `status` is `Proven`
//!   only when proven, else `Not_Proven`. The receipt is `{candidate, counts,
//!   digests, feasible, independent, proven, reference, status}` where
//!   `digests` maps each present input (Schema.json, Dictionary.json,
//!   Map/Mountain.json or maps/Mountain.json, the events file, Policy.json,
//!   Reverse.json, Coverage.json) to its lowercase SHA-256 hex digest; no
//!   timestamps, so two runs are byte-identical.
//! - `MUST` call `Replay::Fn::Fn` to replay the bounded `Args` samples against
//!   the generated contract handlers and write its `{basis, classes, counts,
//!   diffs}` value as `<WaterDir>/Replay.json`, separate from `Parity.json` and
//!   the receipt, and call `Shortcuts::Fn` to write `<WaterDir>/Shortcuts.json`
//!   with the recorded-deterministic `Native` proposals.
//! - `MUST` read the events from `<WaterDir>/Harness/Events.json` when present,
//!   else `<WaterDir>/Events.json`, accepting the drained shape (`{events,
//!   drained, targets}`), a plain array, or `drained[].events`.
//! - `MUST` read each event row's `Port`, `ArgsBytes`, `ResultBytes`, `Error`,
//!   `Flow` and bounded `Args`/`Result` text samples; a missing numeric or
//!   boolean field defaults to 0 / false and a missing `Flow`/`Args`/`Result`
//!   to the empty string; a row whose `Port` normalizes to no schema callable
//!   method or dictionary surface is skipped.
//! - Refuses a missing schema (`Schema_Missing`), dictionary
//!   (`Dictionary_Missing`), events (`Events_Missing`) or reverse artifacts
//!   (`Reverse_Missing`), malformed JSON, a stub whose `SURFACE` const is
//!   missing, disagrees with its file stem or names an undeclared surface
//!   (`Reverse_Stub_Invalid`), a schema-declared surface without a stub
//!   (`Reverse_Stub_Missing`) and an event row without a non-empty string
//!   `Port` (mechanism: `Result`).
//! - Declares the `Analysis` category (`Classification`, `Classify`,
//!   `Expected_Flow`, `Record`, `Shortcuts`) and the `Comparison` category
//!   (`Contract`, `CrossProcess`, `Differential`, `Fn`, `Oracle`, `Replay`,
//!   `UI`); each category router declares its children from
//!   `Parity/<Child>.rs`.
//! - Public re-export contract: `pub use Analysis::*;`, `pub use
//!   Comparison::*;` preserve every old path `Parity::<Child>`.
//!
//! ## Limits
//!
//! - The Reverse stub scan skips `Module.rs` and `Matrix.rs`.
//! - Only the seven event fields named above are read; other recorded fields
//!   (`DurationMS`, `Stack`, `PID`) are ignored.
//! - A row that normalizes to no declared surface is not reported as
//!   `unmatched`; it is left to `Reverse` and `Coverage`.

pub mod Analysis;

pub mod Comparison;

pub use Analysis::*;

pub use Comparison::*;
