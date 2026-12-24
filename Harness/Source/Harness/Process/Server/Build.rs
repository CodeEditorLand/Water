//! # Harness::Harness::Process::Server::Build: Build
//!
//! ## Contract
//!
//! - Leaf `Build` of `Harness::Harness::Process::Server`; the parent router contract applies.

use std::path::Path;

use super::Contract::Cwd;
use super::Contract::CwdGuard::Struct as CwdGuard;
use super::Tree::Reusable;

/// Compiles Rest's custom server tree through the Rest library, or reuses the
/// built tree when `Reusable` holds. The harness never launches upstream's
/// `out` tree; `Root` resolves this same `Layout::Default` target.
///
/// # Errors
///
/// Returns `Rest_Directory_Missing` when `RestRoot` is not a directory or
/// cannot be entered, `Product_Not_Server: <value>` when `Product` is set to
/// another product, `Cwd_Unavailable` when the current directory cannot be
/// read, and `Server_Build_Failed: <message>` when `Rest::Server::Run::Fn::Fn` fails.
pub async fn Fn(RestRoot:&Path) -> Result<(), String> {
	if !RestRoot.is_dir() {
		return Err("Rest_Directory_Missing".into());
	}

	if let Ok(Product) = std::env::var("Product") {
		if !Product.is_empty() && Product != "Server" {
			return Err(format!("Product_Not_Server: {}", Product));
		}
	}

	if Reusable::Fn(RestRoot) {
		println!("server reused");

		return Ok(());
	}

	let _Lock = Cwd::Const.lock().await;

	let Previous =
		std::env::current_dir().map_err(|_| "Cwd_Unavailable".to_string())?;

	std::env::set_current_dir(RestRoot)
		.map_err(|_| "Rest_Directory_Missing".to_string())?;

	let _Guard = CwdGuard { Previous };

	Rest::Server::Run::Fn::Fn()
		.await
		.map_err(|Error| format!("Server_Build_Failed: {}", Error))?;

	println!("server built");

	Ok(())
}
