//! # Flow::Flow: two-way fixpoint over a Water directory
//!
//! ## Contract
//!
//! - `Entry::Fn::Fn(Editor:&Path, WaterDir:&Path, MaxPasses:u32) ->
//!   Result<Value, String>`: runs the fixpoint passes and writes
//!   `<WaterDir>/Flow.json`; `WATER_FLOW_LIVE=1` opts into the live harness.
//!   `Entry::Live::Fn(Editor, WaterDir, MaxPasses)` forces the live harness,
//!   `Entry::Live_Probe::Fn(Editor, WaterDir, MaxPasses, Given)` forces it with
//!   an explicit probe path.
//! - `MUST` run one forward pass in order: schema
//!   (`Schema::Schema::Operation::Fn::Fn`) -> shared surface table
//!   (`Core::Surface::Artifact::Table::Fn`) -> surface
//!   (`Surface::Surface::Fn::Fn`) -> map (`Map::Map::Fn`) -> emit
//!   (`Emit::Emit::Fn`) -> UI scenarios (`Parity::Parity::UI::Generate::Fn`) ->
//!   coverage -> reverse -> parity, then, when live, the harness, a re-read of
//!   `<WaterDir>/Harness/Events.json` and coverage -> reverse -> parity again
//!   (mechanism: `Pass_Fn`). The schema model is parsed once per run and reused
//!   by the schema write and surface stages
//!   (`Schema::Schema::Operation::Model_Fn::Fn`,
//!   `Schema::Schema::Operation::Fn_With_Model::Fn`,
//!   `Surface::Surface::Fn_With_Model::Fn`).
//! - `MUST` digest each pass over the present `Files::Entries` files
//!   (`Schema.json`, `Policy.json`, `Coverage.json`, `Reverse.json`,
//!   `Parity.json`, `Harness/Events.json`) with `Digest::Digest_Fn::Fn`, record
//!   the per-file digests from `Digest::File_Digests::Fn`, and stop when a pass
//!   digest equals the previous one (`stable`) or `MaxPasses` is reached
//!   (mechanism: `for` loop with `break`).
//! - `MUST` write `<WaterDir>/Flow.json` as `{maxPasses, passes:[{pass, digest,
//!   files, coverage:{declared, observed, gap}, parity:{expected, match,
//!   mismatch, unexercised}, live?}], stable}`; `live` is `{requested, events,
//!   exit, port}` and present only on live passes.
//! - `MUST` validate the probe path and port before the first pass so a live
//!   refusal leaves no pass output (mechanism: `Probe_Path`/`Live_Port` before
//!   the loop).
//! - Refuses `MaxPasses` of zero (`Flow refused: MaxPasses_Must_Be_Positive`),
//!   an unwritable `WaterDir` (`Flow refused: WaterDir_Unwritable: <error>`), a
//!   missing `Element/Common` above `WaterDir` (`Common_Source_Missing`), a
//!   missing probe file when live (`Probe_Missing:<path>`), an invalid
//!   `WATER_FLOW_PORT` (`Flow refused: Port_Invalid: <text>`), missing Editor
//!   schema sources (`Schema_Source_Missing`) and any stage error, prefixed
//!   `Flow <stage>: ` (mechanism: `Result`/`?`).
//!
//! ## Limits
//!
//! - Compares each pass digest with the previous pass only, not with every
//!   earlier pass.
//! - `Live_Probe`'s `Given` probe path is validated but not forwarded; the
//!   harness resolves `WATER_PROBE_PATH` from the process environment.
//! - `WATER_FLOW_LIVE` is read once when `Fn` is entered.

pub mod Digest;

pub mod Docs;

pub mod Revision;

pub mod Entry;

mod Pass;

pub mod Support;
