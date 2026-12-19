//! # WaterHarness::Harness::Server: build and locate the VS Code server tree
//!
//! ## What this is
//!
//! `Build` reuses an already-built tree (an entry plus
//! `extensions.manifest.json`) unless `WATER_REBUILD=1`, otherwise it calls
//! `Rest::Server::Fn` as a library (never the Rest CLI). Rest's
//! `Layout::Default` paths are relative to `Element/Rest`, so the call runs
//! under a serialised working-directory guard that restores the previous
//! directory on every exit path. `Root` resolves Rest's own `Layout` target
//! into the tree root; `Entry` picks `serve.js` first and falls back to
//! `out/server-main.js`.
//!
//! ## What it refuses
//!
//! - A missing Rest directory or a `Product` gate that is not `Server`:
//!   `Rest_Directory_Missing` / `Product_Not_Server`.
//! - A failed build: `Server_Build_Failed: <reason>`.
//! - A missing tree or entry: `Server_Tree_Missing` / `Server_Entry_Missing`.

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

/// Rest's `Layout::Default` target tree for `RestRoot` (unresolved).
pub fn Target(RestRoot:&Path) -> PathBuf {
	RestRoot.join(Rest::Layout::Default::Fn().Target)
}

/// True when `Tree` already holds a runnable server tree: `serve.js` or
/// `out/server-main.js` plus `extensions.manifest.json`.
pub fn Reusable_Tree(Tree:&Path) -> bool {
	let Entry = Tree.join("serve.js").is_file()
		|| Tree.join("out").join("server-main.js").is_file();

	let Manifest = Tree.join("extensions.manifest.json").is_file();

	Entry && Manifest
}

/// True when the built server tree can be reused (`WATER_REBUILD=1` forces a
/// rebuild).
pub fn Reusable(RestRoot:&Path) -> bool {
	let Force = std::env::var("WATER_REBUILD")
		.map(|Value| Value == "1")
		.unwrap_or(false);

	if Force {
		return false;
	}

	Reusable_Tree(&Hosted::File::Canonical(&Target(RestRoot)))
}

/// Compiles the server tree through the Rest library, or reuses the built
/// tree when `Reusable` holds.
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
pub fn Root(RestRoot:&Path) -> Result<PathBuf, String> {
	let Paths = Rest::Layout::Default::Fn();

	let Target = Hosted::File::Canonical(&RestRoot.join(Paths.Target));

	if !Target.is_dir() {
		return Err("Server_Tree_Missing".into());
	}

	Ok(Target)
}

/// Picks the server entry relative to `ServerRoot`.
pub fn Entry(ServerRoot:&Path) -> Result<String, String> {
	for Relative in ["serve.js", "out/server-main.js"] {
		if ServerRoot.join(Relative).is_file() {
			return Ok(Relative.to_string());
		}
	}

	Err("Server_Entry_Missing".into())
}
