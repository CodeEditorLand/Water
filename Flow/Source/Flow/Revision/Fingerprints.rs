//! # Flow::Flow::Revision::Fingerprints: Fingerprints
//!
//! ## Contract
//!
//! - Leaf `Fingerprints` of `Flow::Flow::Revision`; the parent router contract
//!   applies.

pub fn Fn(Model:&Model) -> BBTreeMap<String, String> {

	let mut Out:BBTreeMap<String, String> = BBTreeMap::new();

	for Interface in &Model.Interfaces {
		for Field in &Interface.Fields {
			Out.insert(
				format!("VSCodeAPI/{}/{}", Interface.Name, Field.Name),

				format!(
					"field|{}|{}|{}",

					Interface.Name, Field.Name, Field.Type
				),
			);
		}

		for Method in &Interface.Methods {
			Out.insert(
				format!("VSCodeAPI/{}/{}", Interface.Name, Method.Name),

				format!(
					"method|{}|{}|{}",

					Interface.Name, Method.Name, Method.Signature
				),
			);
		}
	}

	for Method in &Model.Methods {
		Out.insert(
			format!("VSCodeAPI/{}/{}", Method.Namespace, Method.Name),

			format!(
				"method|{}|{}|{}|{}",

				Method.Namespace,

				Method.Name,

				Method.Signature,

				Method.Target.join(",")
			),
		);
	}

	for API in &Model.API {
		let Params:Vec<String> = API
			.Params
			.iter()
			.map(|Param| {
				format!("{}:{}:{}", Param.Name, Param.Type, Param.Optional)
			})
			.collect();

		Out.insert(
			format!("VSCodeAPI/{}/{}", API.Namespace, API.Name),

			format!(
				"api|{}|{}|{}|{}",

				API.Namespace,

				API.Name,

				API.Returns,

				Params.join(",")
			),
		);
	}

	Out
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use serde::{Deserialize, Serialize};

use serde_json::{Value, json};

use sha2::Digest as _;

use Schema::Schema::Shape::Model::Struct as Model;

use crate::Flow::Revision::{
	Check::Fn as Check,
	Current::Fn as Current,
	Diff::Fn as Diff,
	Load::Fn as Load,
	Parser_Version::Const as Parser_Version,
	Record::Struct as Record,
	Save::Fn as Save,
	Support::{
		Dts_Path::Fn as Dts_Path,
		File_SHA::Fn as File_SHA,
		Latest::Fn as Latest,
		Sources::Fn as Sources,
	},
};
