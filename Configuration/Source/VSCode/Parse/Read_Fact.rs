//! # VSCode::Parse::Read_Fact: read one declared fact table
//!
//! ## Contract
//!
//! - `Fn<Data: DeserializeOwned>(Dir:&Path, Name:&str) -> Result<Data,
//!   String>`: reads `Dir/Name` and decodes it with `serde_json`, naming the
//!   table on failure.
//!
//! ## Limits
//!
//! - Does not validate the decoded shape beyond `serde`.

pub(super) fn Fn<Data:serde::de::DeserializeOwned>(
	Dir:&Path,

	Name:&str,
) -> Result<Data, String> {

	serde_json::from_str(
		&Hosted::File::Read::Fn(&Dir.join(Name))
			.map_err(|Error| format!("{}: {}", Name, Error))?,
	)
	.map_err(|Error| format!("{}: {}", Name, Error))
}

use std::path::Path;
