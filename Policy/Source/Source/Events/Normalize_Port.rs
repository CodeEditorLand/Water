//! # Policy::Source::Events::Normalize_Port: Normalize_Port
//!
//! ## Contract
//!
//! - `Normalize_Port(<Graph>, <Port>) -> Option<String>`: normalizes
//!   `VSCodeAPI/<ns>/<method>`, `ExtHostRPC/<ProxyIdentifier.value>/<method>`,
//!   `Workbench/<channel>/<method>` and `Command:<id>` ports.

pub fn Fn(Graph:&Graph, Port:&str) -> Option<String> {
	if Port.starts_with("VSCodeAPI/") {
		if Graph.Surfaces.iter().any(|Surface| Surface == Port) {
			return Some(Port.to_string());
		}

		return None;
	}

	if let Some(Rest) = Port.strip_prefix("ExtHostRPC/") {
		let (Identifier, Method) = Rest.split_once('/')?;

		if Method.is_empty() {
			return None;
		}

		let Canonical = Graph
			.Channel_Aliases
			.get(Identifier)
			.cloned()
			.unwrap_or_else(|| Identifier.to_string());

		let Canonical_Method = if Graph
			.Host
			.contains_key(&format!("{}.{}", Canonical, Method))
		{
			Method.to_string()
		} else if Graph.Host.contains_key(&format!("{}.${}", Canonical, Method))
		{
			format!("${}", Method)
		} else {
			return None;
		};

		return Some(format!("ExtHostRPC/{}/{}", Canonical, Canonical_Method));
	}

	if let Some(Rest) = Port.strip_prefix("Workbench/") {
		let (Channel, Method) = Rest.split_once('/')?;

		if Graph.Host.contains_key(&format!("{}.{}", Channel, Method)) {
			return Some(Port.to_string());
		}

		return None;
	}

	if Port.starts_with("Command:") {
		if Graph.Symbols.contains_key(Port) {
			return Some(Port.to_string());
		}

		return None;
	}

	None
}

use std::path::Path;
use bbtree::unsync::BBTreeSet;
use serde_json::Value;
use crate::Digest;
use crate::Contract::Model::Structure::Graph::Struct as Graph;
use crate::Contract::Model::Evidence::Observed_Row::Struct as Observed_Row;
use crate::Contract::Model::Evidence::Observed_Summary::Struct as Observed_Summary;
use crate::Source::Events::Apply::Fn as Apply;
use crate::Source::Events::Apply_Path::Fn as Apply_Path;
use crate::Source::Events::Read::Fn as Read;
use crate::Source::Events::Parse_Rows::Fn as Parse_Rows;
use crate::Source::Events::Event_Row::Fn as Event_Row;
