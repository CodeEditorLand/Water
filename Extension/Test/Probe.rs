//! # LibraryExtension::Test::Probe: probe runner renderer, RPC, MessagePort and child contract
//!
//! ## Contract
//!
//! - Compiles `Addon/Probe.ts` and the `Test/Probe` runner, preload and child
//!   sources through `Compile::Probe!` (Rest at build time), writes them into a
//!   temporary directory and runs `node Runner.js Probe.js Preload.js
//!   Child.js`.
//! - `MUST` record the renderer (`VSCodeAPI/window/*`), RPC (`ExtHostRPC/*`),
//!   `MessagePort/postMessage` and `Node/child_process/fork` surfaces under the
//!   active `Flow`, propagate the renderer flow into nested RPC calls, and
//!   forward child-process rows over IPC with the child's PID under the same
//!   `flow/child` flow id.
//! - `MUST` fail when a surface, flow id or child PID propagation is missing
//!   (mechanism: `assert!`/`assert_eq!`).
//! - Compiles `Test/UI/Runner/Runner.ts` and `Test/UI/VSCode/VSCode.ts` through
//!   `Compile::Probe!`, builds the extension with
//!   `LibraryExtension::Build::Fn::Fn` so `UI.json` copies to
//!   `UIScenarios.json`, and runs `node Runner.js <extension.js>`; proves the
//!   driver loads deduped/sorted scenarios, skips unsafe commands and unknown
//!   kinds, drives at most 32 safe scenarios with `Step = Scenario.ID` (view
//!   `Container` fallback included), records `ui/ok` rows on
//!   `VSCodeAPI/commands/executeCommand`, and falls back to the fixed UI
//!   sequence when no scenario table exists.
//!
//! ## Limits
//!
//! - Test harness only; it does not load `probe.node` or a real VS Code host.
//! - Requires `node` on `PATH`; it does not skip when `node` is absent.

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

#[path = "Probe/Runner.rs"]
pub mod Runner;

#[path = "Probe/UI.rs"]
pub mod UI;

#[path = "Probe/Support.rs"]
mod Support;
