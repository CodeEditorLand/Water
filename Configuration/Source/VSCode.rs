//! # LibraryWater::VSCode: VS Code repository adapter (class D)
//!
//! ## Contract
//!
//! - `Parse::Fn(Repo:&Path) -> Result<Report::Struct, String>`: parses
//!   `src/vscode-dts/vscode.d.ts`,
//!   `src/vs/workbench/api/common/extHost.protocol.ts`,
//!   `extensions/*/package.json` and the feature directories into a `Fabric`
//!   plus a `Report::Struct` of counts.
//! - `MUST` include the `vscode.d.ts` surfaces, the `*Shape` interfaces, the
//!   `Boundary/RPCProtocol` → `Host/ExtHost` → `Capability/OS` chain and the
//!   builtin `Node/<builtin>` surfaces in the Fabric.
//! - Refuses a missing `vscode.d.ts` or `extHost.protocol.ts` with the file
//!   label (mechanism: `Result` from `File::Read` mapped to `String`).
//! - Refuses a weave that fails legality (mechanism: `Result` from
//!   `Fabric::Enumerate`).
//!
//! ## Limits
//!
//! - Counts come from OXC AST nodes via `Schema::Schema::Inventory`, not a full
//!   TypeScript evaluation.
//! - Nothing at this level: declaration file; `Parse` and `Report` own the
//!   behaviour.

pub mod Parse;

pub mod Report;
