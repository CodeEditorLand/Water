//! # Flow::Test::Flow: fixpoint and selfcheck contract
//!
//! ## Contract
//!
//! - `Model() -> Model`: the fixture schema - the 14 `ILanguageFeaturesService`
//!   fields plus the matching `register*Provider` methods.
//! - `Tree() -> (TempDir, PathBuf, PathBuf)`: builds a temporary Land-shaped
//!   tree with `Element/Common` ProviderType, a sibling `Element/Mountain`,
//!   vendored-Editor-shaped schema TypeScript sources from `Schema::Fixture`, a
//!   minimal `extHost.protocol.ts` fixture naming the exact
//!   `ExtHostLanguageFeaturesShape` methods, and a prepared
//!   `Element/Water/Target` (schema, dictionary, map, events).
//! - Proves a stable fixpoint: the second pass repeats the digest and the loop
//!   stops with `stable: true` and two pass records.
//! - Proves changing `Policy.json` changes the digest and the recorded pass
//!   digest.
//! - Proves a cap of one pass stops with `stable: false`, and zero passes is
//!   refused with `MaxPasses_Must_Be_Positive`.
//! - Proves offline pass records carry no `live` marker.
//! - Proves `Flow::Entry::Live_Probe::Fn` refuses a missing probe with
//!   `Probe_Missing:<path>` before running any pass or writing `Flow.json`.
//! - Proves `Selfcheck::Fn::Fn` reports `ok: true` with every gate in order when
//!   the gates and `Policy.json` hold, records `ok: false` checks while still
//!   writing `Selfcheck.json` when `Policy.json`, `RouteState.json` or all
//!   inputs are missing, and fails the `naming` check when an emitted
//!   identifier is not in the schema or dictionary. The bounded `tests` gate is
//!   reported last and skips with a passing detail while running inside this
//!   test binary.
//!
//! ## Limits
//!
//! - Fixture tests over temporary directories; they do not run against the real
//!   Land tree or a live server.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

#[path = "Flow/Fixpoint.rs"]
pub mod Fixpoint;

#[path = "Flow/Selfcheck.rs"]
pub mod Selfcheck;

#[path = "Flow/Generated.rs"]
pub mod Generated;

#[path = "Flow/Support.rs"]
mod Support;
