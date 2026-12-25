//! # LibraryExtension::Build: write the extension package
//!
//! ## Contract
//!
//! - `Fn::Fn(WaterDir:&Path, Out:&Path) -> Result<(), String>` and
//!   `With_Policy::Fn(WaterDir:&Path, Policy:&Path, Out:&Path) -> Result<(),
//!   String>`: write the base package into `Out`: `extension.js` from
//!   `LibraryExtension::Text`, `Dictionary.json` copied from `WaterDir`,
//!   `UIScenarios.json` copied from `WaterDir/UI.json` when present,
//!   `FuzzSkip.json` from the policy, and `package.json` (name `water-probe`,
//!   main `./extension.js`, activation `*`, commands `waterProbe.fuzz`,
//!   `waterProbe.find`, `waterProbe.ui`, engines vscode `^1.80.0`).
//! - `Package::Copy_UI::Fn(WaterDir:&Path, Out:&Path) -> Result<(), String>`:
//!   copies `WaterDir/UI.json` to `Out/UIScenarios.json` when the source
//!   exists, so the extension driver consumes the generated scenario table.
//! - `Policy::Parse_Policy::Fn(Text:&str) -> Result<Vec<Policy_Surface>,
//!   String>`: reads the `surfaces` array; `Surface` is required and non-empty,
//!   `Effect`, `Reason` and `Channel` are optional strings, `Strategy` must be
//!   `Fuzz`, `Mock`, `Sandbox` or `Skip` (derived from the legacy `Skip` flag
//!   when absent), and `Skip` is the legacy flag or a `Skip` strategy.
//! - `Policy::Policy_Value::Fn(Surfaces:&[Policy_Surface]) ->
//!   serde_json::Value`: renders `FuzzSkip` (Skip or External full entries),
//!   `Fuzzable` (Fuzz surface names), `Mock` (Mock entries) and `Sandbox`
//!   (Sandbox entries), in policy order.
//! - `API::API_Value::Fn(Model:&Schema::Schema::Shape::Model::Struct) ->
//!   serde_json::Value`: the first-overload parameter map from
//!   `Schema::Schema::Operation::API_Params::Fn`, keyed `Namespace.Name`;
//!   `API::Write_API_Data::Fn` writes it as `API.json`.
//! - `Synthetic::Fn::Fn(Schema:&Path, Dictionary:&Path, Out:&Path)` and
//!   `Synthetic::With_WaterDir::Fn(Schema:&Path, WaterDir:&Path,
//!   Policy:Option<&Path>, Out:&Path)` read `Schema.json` into
//!   `Schema::Schema::Shape::Model::Struct` and delegate to
//!   `LibraryExtension::Synthetic::With_Policy::Fn`, returning the number of
//!   schema method call sites; `Synthetic::From_Model::Fn` skips the file read.
//!   The synthetic package also carries `UIScenarios.json` copied from
//!   `WaterDir/UI.json` when present.
//! - `MUST` write `FuzzSkip.json` and `package.json` on every path and
//!   `API.json` on the synthetic path only (mechanism:
//!   `API::Write_API_Data::Fn` is called only by
//!   `LibraryExtension::Synthetic::With_Policy::Fn`).
//! - Refuses a missing dictionary (`Dictionary_Missing`), a missing policy
//!   (`Policy_Missing`), a malformed policy (`Policy_Invalid: <reason>`), a
//!   missing schema (`Schema_Missing`) and an invalid schema (`Schema_Invalid:
//!   <reason>`) (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not validate that policy surfaces exist in the dictionary.
//! - Does not validate `Effect` values; any string is accepted.
//! - `API::API_Value::Fn` falls back to `{}` when the parameter map cannot
//!   serialize.
//! - `Synthetic::Fn::Fn` and `Synthetic::From_Model::Fn` take `<WaterDir>` from
//!   `Dictionary.json`'s parent, falling back to `.` when it has none.

pub mod API;

pub mod Fn;

pub mod Package;

pub mod Policy;

pub mod Synthetic;

pub mod With_Policy;
