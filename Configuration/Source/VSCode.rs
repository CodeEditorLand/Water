//! # LibraryWater::VSCode: VS Code repository adapter (class D)
//!
//! ## Contract
//!
//! - `Parse::Fn(Repo:&Path) -> Result<Report::Struct, String>`: prefers Rest's
//!   declared fact rows in `Target/Knowledge.redb` (`Store::Upstream::VSCodeDTS`,
//!   `VSCodeProtocol`, `VSCodeSchema`) for the `vscode.d.ts`
//!   inventory, protocol inventory and schema model, and always reads
//!   `extensions/*/package.json` and the feature directories, into a `Fabric`
//!   plus a `Report::Struct` of counts. Falls back to parsing
//!   `src/vscode-dts/vscode.d.ts`,
//!   `src/vs/workbench/api/common/extHost.protocol.ts`,
//!   `src/vs/editor/common/services/languageFeatures.ts` and
//!   `src/vs/workbench/api/common/extHost.api.impl.ts` when the fact tables are
//!   absent.
//! - `MUST` include the `vscode.d.ts` surfaces, the `*Shape` interfaces, the
//!   `Boundary/RPCProtocol` → `Host/ExtHost` → `Capability/OS` chain and the
//!   builtin `Node/<builtin>` surfaces in the Fabric.
//! - Refuses a missing `vscode.d.ts` or `extHost.protocol.ts` on the fallback
//!   path with the file label (mechanism: `Result` from `File::Read` mapped to
//!   `String`), and a present but unreadable or malformed fact table with the
//!   table name.
//! - Refuses a weave that fails legality (mechanism: `Result` from
//!   `Fabric::Enumerate`).
//!
//! ## Limits
//!
//! - Counts come from OXC AST nodes via `Schema::Schema::Inventory` (or the
//!   same inventory Rest publishes as `Store::Upstream` rows), not a full
//!   TypeScript evaluation.
//! - Nothing at this level: declaration file; `Parse` and `Report` own the
//!   behaviour.

#[path = "VSCode/Parse.rs"]
pub mod Parse;

#[path = "VSCode/Report.rs"]
pub mod Report;
