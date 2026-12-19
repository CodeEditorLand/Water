//! # Water::VSCode: VS Code repository adapter (class D)
//!
//! ## What this is
//!
//! Parses the vendored VS Code tree into Water's Fabric: surfaces from
//! `src/vscode-dts/vscode.d.ts`, RPC shapes and `$` methods from
//! `src/vs/workbench/api/common/extHost.protocol.ts`, manifests and
//! contributions from `extensions/*/package.json`, feature areas from
//! `src/vs/{workbench,editor}/contrib` and `src/vs/platform`. Produces a
//! `VSCode::Report::Struct` carrying counts and the built `Fabric::Struct`.
//!
//! ## What it refuses
//!
//! - A missing source file (`vscode.d.ts`, `extHost.protocol.ts`): refused with
//!   the file path.
//! - A weave that fails legality: refused by `Fabric::Enumerate`.

pub mod Parse;

pub mod Report;
