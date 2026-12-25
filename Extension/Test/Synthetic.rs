//! # LibraryExtension::Test::Synthetic: schema-driven generation and policy contract
//!
//! ## Contract
//!
//! - Covers `Synthetic::Fn::Fn`, `Synthetic::With_Policy::Fn`,
//!   `Build::Synthetic::Fn::Fn`, `Build::Fn::Fn`, `Build::With_Policy::Fn` and
//!   `Build::Policy::Parse_Policy::Fn`: generated `package.json` commands and
//!   `extension.js` call sites carry exactly the schema's
//!   `languages.register*Provider` names, no invented or near-duplicate names.
//! - Covers the fuzzer activation contract in the compiled `Extension.ts`:
//!   strategy maps loaded from `FuzzSkip.json`, sequential execution in
//!   selection order without wall-clock timeouts, deadlines or concurrency,
//!   guarded `executeCommand`, deterministic selection and exact
//!   `Port`/`Flow`/error recording.
//! - Covers policy parsing: malformed JSON, missing `surfaces`, non-boolean
//!   `Skip`, missing `Surface` and unknown `Strategy` refuse with
//!   `Policy_Invalid:`; a policy without `Strategy` derives it from `Skip`.
//! - Covers `API.json` emission from the fixture schema and typed-argument
//!   synthesis through the `node` harness (`typed-args.cjs` +
//!   `vscode-stub.js`).
//! - `UI_Scenarios_Copy_From_Generated_Table` proves
//!   `Build::Package::Copy_UI::Fn` and the base/synthetic builds copy
//!   `WaterDir/UI.json` to `Out/UIScenarios.json` and copy nothing when the
//!   source is absent.
//! - `MUST` fail when a generated identifier is absent from the schema, a base
//!   command is missing, the Rest-only build breaks, or a policy is not refused
//!   (mechanism: `assert!`/`assert_eq!`).
//!
//! ## Limits
//!
//! - Requires `node` on `PATH` for the typed-args test; it does not skip when
//!   `node` is absent.
//! - Only `Generates_Exact_Method_Names_From_Schema` prefers the real VS Code
//!   schema files; the other tests read the `Element/Water/Extension/Test/
//!   Fixtures` files.
//! - The fuzzer assertions match substrings of the compiled text, not runtime
//!   behaviour.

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

#[path = "Synthetic/Synthetic.rs"]
pub mod Synthetic;

#[path = "Synthetic/Build.rs"]
pub mod Build;

#[path = "Synthetic/Policy.rs"]
pub mod Policy;

#[path = "Synthetic/UI.rs"]
pub mod UI;

#[path = "Synthetic/Support.rs"]
mod Support;
