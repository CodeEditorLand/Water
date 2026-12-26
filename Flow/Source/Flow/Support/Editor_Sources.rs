//! # Flow::Flow::Support::Editor_Sources: Editor_Sources
//!
//! ## Contract
//!
//! - Leaf `Support::Editor_Sources` of `Flow::Flow`; the parent router contract
//!   applies.

pub(in crate::Flow) fn Fn(Editor:&Path) -> Result<(PathBuf, PathBuf), String> {

	let Features = Path::new("vs")
		.join("editor")
		.join("common")
		.join("services")
		.join("languageFeatures.ts");

	let ExtHost = Path::new("vs")
		.join("workbench")
		.join("api")
		.join("common")
		.join("extHost.api.impl.ts");

	for Base in [Editor.join("src"), Editor.to_path_buf()] {
		let FeaturesPath = Base.join(&Features);

		let ExtHostPath = Base.join(&ExtHost);

		if FeaturesPath.is_file() && ExtHostPath.is_file() {
			return Ok((FeaturesPath, ExtHostPath));
		}
	}

	Err(format!(
		"Schema_Source_Missing: {} (expected \
		 src/vs/editor/common/services/languageFeatures.ts and \
		 src/vs/workbench/api/common/extHost.api.impl.ts)",
		Editor.display()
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
		Common_Of::Fn as Common_Of,
		Counts_Of::Fn as Counts_Of,
		Events_Count::Fn as Events_Count,
		Field::Fn as Field,
		Live_Env::Fn as Live_Env,
		Live_Port::Fn as Live_Port,
		Probe_Path::Fn as Probe_Path,
	},
};
