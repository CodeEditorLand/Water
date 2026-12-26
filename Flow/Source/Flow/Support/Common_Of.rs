//! # Flow::Flow::Support::Common_Of: Common_Of
//!
//! ## Contract
//!
//! - Leaf `Support::Common_Of` of `Flow::Flow`; the parent router contract
//!   applies.

pub(in crate::Flow) fn Fn(WaterDir:&Path) -> Result<PathBuf, String> {

	let Marker = Path::new("Element")
		.join("Common")
		.join("Configuration")
		.join("Source")
		.join("LanguageFeature")
		.join("DTO")
		.join("ProviderType.rs");

	for Ancestor in WaterDir.ancestors() {
		if Ancestor.join(&Marker).is_file() {
			return Ok(Ancestor.join("Element").join("Common"));
		}
	}

	Err(format!(
		"Common_Source_Missing: no \
		 Element/Common/Configuration/Source/LanguageFeature/DTO/ProviderType.\
		 rs above {}",
		WaterDir.display()
	))
}

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::Flow::{
	Digest,
	Entry::{Live::Fn as Live, Live_Probe::Fn as Live_Probe},
	Pass::{
		Harness_Fn::Fn as Harness_Fn,
		Pass_Fn::Fn as Pass_Fn,
		Run::Fn as Run,
	},
	Revision,
	Support::{
		Counts_Of::Fn as Counts_Of,
		Editor_Sources::Fn as Editor_Sources,
		Events_Count::Fn as Events_Count,
		Field::Fn as Field,
		Live_Env::Fn as Live_Env,
		Live_Port::Fn as Live_Port,
		Probe_Path::Fn as Probe_Path,
	},
};
