//! # VSCode::Parse::Read_Fact: read one declared fact table
//!
//! ## Contract
//!
//! - `Fn<Data: DeserializeOwned>(Dir:&Path, Name:&str) -> Result<Data, String>`:
//!   reads `Dir/Name` and decodes it with `serde_json`, naming the table on
//!   failure.
//!
//! ## Limits
//!
//! - Does not validate the decoded shape beyond `serde`.

pub(super) fn Fn<Data:serde::de::DeserializeOwned>(
	Dir:&Path,

	Name:&str,
) -> Result<Data, String> {
	let Path = Dir.join(Name);

	let Text = Hosted::File::Read::Fn(&Path)
		.map_err(|Error| format!("{}: {}", Name, Error))?;

	serde_json::from_str(&Text).map_err(|Error| format!("{}: {}", Name, Error))
}

use std::path::Path;
