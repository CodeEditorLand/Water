//! # Harness::Harness::Process::Server: build and locate Rest's server tree
//!
//! ## Contract
//!
//! - `Build::Fn(RestRoot) -> Result<(), String>`: reuses an already-built tree
//!   (an entry plus `extensions.manifest.json`) unless `WATER_REBUILD=1`,
//!   otherwise calls `Rest::Server::Run::Fn::Fn` as a library (never the Rest
//!   CLI) under a serialised working-directory guard that restores the previous
//!   directory on every exit path.
//! - `Tree::Root::Fn(RestRoot) -> Result<PathBuf, String>`: resolves Rest's own
//!   `Layout::Default` target (`Element/Rest/Target/Microsoft/VSCode`) into the
//!   absolute tree root; this compiled custom build is the server the probe
//!   attaches to, not upstream's `Dependency/.../Editor/out`.
//! - `Tree::Entry::Fn(ServerRoot) -> Result<String, String>`: picks `serve.js`
//!   first and falls back to `out/server-main.js` inside Rest's target tree.
//! - `Tree::Target::Fn(RestRoot) -> PathBuf`: Rest's `Layout::Default` target,
//!   unresolved.
//! - `Tree::Reusable::Fn(RestRoot) -> bool` and `Tree::Reusable_Tree::Fn(Tree)
//!   -> bool`: whether the built tree holds a runnable entry and
//!   `extensions.manifest.json`.
//! - Refuses a missing Rest directory or a `Product` gate that is not `Server`
//!   (`Rest_Directory_Missing`, `Product_Not_Server`), a failed build
//!   (`Server_Build_Failed: <reason>`), a current-directory read failure
//!   (`Cwd_Unavailable`) and a missing tree or entry (`Server_Tree_Missing`,
//!   `Server_Entry_Missing`) (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not interpret `Product` beyond refusing a non-empty value other than
//!   `Server`.
//! - The working-directory change is process-wide; concurrent builds in one
//!   process are serialised, not isolated.

pub mod Build;

pub mod Contract;

pub mod Tree;
