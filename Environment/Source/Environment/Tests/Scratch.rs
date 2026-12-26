//! # Environment::Environment::Tests::Scratch: create a scratch directory
//!
//! ## Contract
//!
//! - `Fn(Name:&str) -> std::path::PathBuf`: creates a fresh scratch directory
//!   under the system temp directory and returns its path.
//!
//! ## Limits
//!
//! - Removes any existing directory at the generated path first.

pub(super) fn Fn(Name:&str) -> std::path::PathBuf {

	let Dir = std::env::temp_dir().join(format!(
		"Environment-{}-{}-{}",

		std::process::id(),

		Name,

		Counter::Const.fetch_add(1, Ordering::SeqCst)
	));

	let _ = std::fs::remove_dir_all(&Dir);

	File::Ensure::Fn(&Dir).unwrap();

	Dir
}

use std::sync::atomic::Ordering;

use Hosted::File;

use super::Counter;
