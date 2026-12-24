//! # Flow::Flow::Revision::Fingerprints: Fingerprints
//!
//! ## Contract
//!
//! - Leaf `Fingerprints` of `Flow::Flow::Revision`; the parent router contract applies.

use std::path::{Path, PathBuf};
use bbtree::unsync::BBTreeMap;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::Digest as _;
use Schema::Schema::Shape::Model::Struct as Model;
use crate::Flow::Revision::Parser_Version::Const as Parser_Version;
use crate::Flow::Revision::Record::Struct as Record;
use crate::Flow::Revision::Load::Fn as Load;
use crate::Flow::Revision::Save::Fn as Save;
use crate::Flow::Revision::Current::Fn as Current;
use crate::Flow::Revision::Check::Fn as Check;
use crate::Flow::Revision::Diff::Fn as Diff;
use crate::Flow::Revision::Support::Latest::Fn as Latest;
use crate::Flow::Revision::Support::Sources::Fn as Sources;
use crate::Flow::Revision::Support::Dts_Path::Fn as Dts_Path;
use crate::Flow::Revision::Support::File_SHA::Fn as File_SHA;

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
