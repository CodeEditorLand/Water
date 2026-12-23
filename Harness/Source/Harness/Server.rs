//! # Harness::Harness::Server: build and locate Rest's server tree
//!
//! ## Contract
//!
//! - `Build(RestRoot) -> Result<(), String>`: reuses an already-built tree (an
//!   entry plus `extensions.manifest.json`) unless `WATER_REBUILD=1`, otherwise
//!   calls `Rest::Server::Fn` as a library (never the Rest CLI) under a
//!   serialised working-directory guard that restores the previous directory on
//!   every exit path.
//! - `Root(RestRoot) -> Result<PathBuf, String>`: resolves Rest's own
//!   `Layout::Default` target (`Element/Rest/Target/Microsoft/VSCode`) into the
//!   absolute tree root; this compiled custom build is the server the probe
//!   attaches to, not upstream's `Dependency/.../Editor/out`.
//! - `Entry(ServerRoot) -> Result<String, String>`: picks `serve.js` first and
//!   falls back to `out/server-main.js` inside Rest's target tree.
//! - `Target(RestRoot) -> PathBuf`: Rest's `Layout::Default` target,
//!   unresolved.
//! - `Reusable(RestRoot) -> bool` and `Reusable_Tree(Tree) -> bool`: whether
//!   the built tree holds a runnable entry and `extensions.manifest.json`.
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

use std::path::{Path, PathBuf};

use tokio::sync::Mutex;

/// Serialises the process-wide working-directory change across concurrent
/// harness calls in one process.
static Cwd:Mutex<()> = Mutex::const_new(());

/// Restores the working directory when the build scope ends.
struct CwdGuard {
	Previous:PathBuf,
}

impl Drop for CwdGuard {
	fn drop(&mut self) { let _ = std::env::set_current_dir(&self.Previous); }
}

/// Rest's `Layout::Default` target tree for `RestRoot` (unresolved):
/// `Element/Rest/Target/Microsoft/VSCode`.
pub fn Target(RestRoot:&Path) -> PathBuf {
	RestRoot.join(Rest::Layout::Default::Fn().Target)
}

/// True when `Tree` already holds a runnable server tree: `serve.js` or
/// `out/server-main.js` plus `extensions.manifest.json`.
pub fn Reusable_Tree(Tree:&Path) -> bool {
	(Tree.join("serve.js").is_file()
		|| Tree.join("out").join("server-main.js").is_file())
		&& Tree.join("extensions.manifest.json").is_file()
}

/// True when the built server tree can be reused (`WATER_REBUILD=1` forces a
/// rebuild).
pub fn Reusable(RestRoot:&Path) -> bool {
	if std::env::var("WATER_REBUILD").map(|Value| Value == "1").unwrap_or(false)
	{
		return false;
	}

	Reusable_Tree(&Hosted::File::Canonical::Fn(&Target(RestRoot)))
}

/// Compiles Rest's custom server tree through the Rest library, or reuses the
/// built tree when `Reusable` holds. The harness never launches upstream's
/// `out` tree; `Root` resolves this same `Layout::Default` target.
///
/// # Errors
///
/// Returns `Rest_Directory_Missing` when `RestRoot` is not a directory or
/// cannot be entered, `Product_Not_Server: <value>` when `Product` is set to
/// another product, `Cwd_Unavailable` when the current directory cannot be
/// read, and `Server_Build_Failed: <message>` when `Rest::Server::Fn` fails.
pub async fn Build(RestRoot:&Path) -> Result<(), String> {
	if !RestRoot.is_dir() {
		return Err("Rest_Directory_Missing".into());
	}

	if let Ok(Product) = std::env::var("Product") {
		if !Product.is_empty() && Product != "Server" {
			return Err(format!("Product_Not_Server: {}", Product));
		}
	}

	if Reusable(RestRoot) {
		println!("server reused");

		return Ok(());
	}

	let _Lock = Cwd.lock().await;

	let Previous =
		std::env::current_dir().map_err(|_| "Cwd_Unavailable".to_string())?;

	std::env::set_current_dir(RestRoot)
		.map_err(|_| "Rest_Directory_Missing".to_string())?;

	let _Guard = CwdGuard { Previous };

	Rest::Server::Fn()
		.await
		.map_err(|Error| format!("Server_Build_Failed: {}", Error))?;

	println!("server built");

	Ok(())
}

/// Resolves Rest's `Layout::Default` target into the absolute tree root.
///
/// # Errors
///
/// Returns `Server_Tree_Missing` when the resolved target is not a directory.
pub fn Root(RestRoot:&Path) -> Result<PathBuf, String> {
	let Paths = Rest::Layout::Default::Fn();

	let Target = Hosted::File::Canonical::Fn(&RestRoot.join(Paths.Target));

	if !Target.is_dir() {
		return Err("Server_Tree_Missing".into());
	}

	Ok(Target)
}

/// Picks the server entry relative to `ServerRoot`.
///
/// # Errors
///
/// Returns `Server_Entry_Missing` when neither `serve.js` nor
/// `out/server-main.js` is a file.
pub fn Entry(ServerRoot:&Path) -> Result<String, String> {
	for Relative in ["serve.js", "out/server-main.js"] {
		if ServerRoot.join(Relative).is_file() {
			return Ok(Relative.to_string());
		}
	}

	Err("Server_Entry_Missing".into())
}
