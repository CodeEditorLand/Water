//! # Policy::Source::Events: observed stack evidence from `Harness/Events.json`
//!
//! ## Contract
//!
//! - `Apply(<Graph>, <WaterDir>) -> Result<Observed_Summary, String>`: applies
//!   `<WaterDir>/Harness/Events.json` when present.
//! - `Apply_Path(<Graph>, <Path>, <Display_Path>) -> Result<Observed_Summary,
//!   String>`: applies events from an explicit path; a missing file resets
//!   `Observed` to default and returns `Ok`.
//! - `Read(<Path>) -> Result<Vec<Observed_Row>, String>`: reads and parses
//!   event rows.
//! - `Parse_Rows(<Text>, <Path>) -> Result<Vec<Observed_Row>, String>`: accepts
//!   an `events` array, a `drained` array of entries carrying `events`, or a
//!   top-level array.
//! - `Normalize_Port(<Graph>, <Port>) -> Option<String>`: normalizes
//!   `VSCodeAPI/<ns>/<method>`, `ExtHostRPC/<ProxyIdentifier.value>/<method>`,
//!   `Workbench/<channel>/<method>` and `Command:<id>` ports.
//! - `MUST` merge each stack chain as `ObservedStack` edges with `ReturnUsed`
//!   set.
//! - Refuses malformed JSON, non-UTF-8 input, non-object event rows and
//!   non-string `Port`/`Stack` fields when the file is present (mechanism:
//!   `Result` with the path in the message).
//!
//! ## Limits
//!
//! - A missing file is not an error in `Apply`/`Apply_Path`; observed evidence
//!   is absent.
//! - Ports that do not match a known surface, channel, alias or command symbol
//!   are ignored.
//! - Observed edges are merged into the static graph, not substituted for it.

pub mod Apply;

pub mod Apply_Path;

pub mod Read;

pub mod Parse_Rows;

mod Event_Row;

pub mod Normalize_Port;
