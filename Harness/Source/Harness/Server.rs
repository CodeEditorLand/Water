//! # WaterHarness::Harness::Server: build and locate the VS Code server tree
//!
//! ## What this is
//!
//! `Build` calls `Rest::Server::Fn` as a library (never the Rest CLI). Rest's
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

/// Compiles the server tree through the Rest library.
pub async fn Build(RestRoot:&Path) -> Result<(), String> {
	if !RestRoot.is_dir() {
		return Err("Rest_Directory_Missing".into());
	}

	if let Ok(Product) = std::env::var("Product") {
		if !Product.is_empty() && Product != "Server" {
			return Err(format!("Product_Not_Server: {}", Product));
		}
	}

	let _Lock = Cwd.lock().await;

	let Previous =
		std::env::current_dir().map_err(|_| "Cwd_Unavailable".to_string())?;

	std::env::set_current_dir(RestRoot)
		.map_err(|_| "Rest_Directory_Missing".to_string())?;

	let _Guard = CwdGuard { Previous };

	Rest::Server::Fn()
		.await
		.map_err(|Error| format!("Server_Build_Failed: {}", Error))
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
