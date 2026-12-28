//! # Harness::Harness::Stage::Activate::Data::URI_Components: URI Components
//!
//! ## Contract
//!
//! - Leaf `URI_Components` of `Harness::Harness::Stage::Activate::Data`; the
//!   parent router contract applies.

/// Splits `Path` into the URI `authority` and forward-slash `path` that
/// `URI.revive` expects. POSIX paths are already URI paths; on Windows a drive
/// path gains a leading `/` (`C:\x` -> `/C:/x`) and a UNC path moves its server
/// into the authority (`\\server\share\x` -> `server`, `/share/x`).
pub(super) fn Fn(Path:&Path) -> (String, String) {

	#[cfg(windows)]
	{
		let Raw = Path.to_string_lossy().to_string();

		// `std::fs::canonicalize` returns a verbatim `\\?\` path on Windows;
		// strip it so the drive or UNC server is recognised below.
		let Plain = match Raw.strip_prefix(r"\\?\UNC\") {
			Some(Rest) => format!(r"\\{}", Rest),

			None => Raw.strip_prefix(r"\\?\").unwrap_or(&Raw).to_string(),
		};

		let Slashed = Hosted::Path::Slash::Fn(&Plain);

		if let Some(Rest) = Slashed.strip_prefix("//") {
			match Rest.split_once('/') {
				Some((Authority, Tail)) => {
					(Authority.to_string(), format!("/{}", Tail))
				},

				None => (Rest.to_string(), "/".to_string()),
			}
		} else if Slashed.starts_with('/') {
			(String::new(), Slashed)
		} else {
			(String::new(), format!("/{}", Slashed))
		}
	}

	#[cfg(not(windows))]
	{
		(String::new(), Path.to_string_lossy().to_string())
	}
}

use std::path::Path;
