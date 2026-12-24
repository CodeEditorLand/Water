//! # Policy::Surface::RouteRecord::Policy_Rows: Policy_Rows
//!
//! ## Contract
//!
//! - `Policy_Rows() -> Vec<Policy_Row>` projects every record row into a Policy
//!   route row with `Strategy`, `Reason`, `Witness`, `Evidence` and a
//!   deterministic SHA-256 `Digest`.

pub fn Fn() -> Vec<Policy_Row> {
	let mut Out:Vec<Policy_Row> = Rows()
		.into_iter()
		.map(|Row| {
			let Strategy = if Row.Status == "Valid" {
				"Fuzz".to_string()
			} else {
				"Skip".to_string()
			};

			let Witness =
				vec![format!("Routes.json/{}", Row.ID), Row.Evidence.clone()];

			let mut Policy = Policy_Row {
				ID:Row.ID,
				Kind:Row.Kind,
				Route:Row.Route,
				Shell:Row.Shell,
				Workbench:Row.Workbench,
				ExtensionHost:Row.ExtensionHost,
				Transport:Row.Transport,
				Compile:Row.Compile,
				Status:Row.Status,
				Strategy,
				Reason:Row.Reason,
				Witness,
				Evidence:Row.Evidence,
				Digest:String::new(),
			};

			let Canonical = json!({
				"Compile": Policy.Compile,
				"Evidence": Policy.Evidence,
				"ExtensionHost": Policy.ExtensionHost,
				"ID": Policy.ID,
				"Kind": Policy.Kind,
				"Reason": Policy.Reason,
				"Route": Policy.Route,
				"Shell": Policy.Shell,
				"Status": Policy.Status,
				"Strategy": Policy.Strategy,
				"Transport": Policy.Transport,
				"Witness": Policy.Witness,
				"Workbench": Policy.Workbench,
			});

	Policy.Digest = crate::Digest::Text::Fn(&Canonical.to_string());

			Policy
		})
		.collect();

	Out.sort_by(|Left, Right| Left.ID.cmp(&Right.ID));

	Out
}

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use crate::Surface::RouteRecord::Constants::Shells::Const as SHELLS;
use crate::Surface::RouteRecord::Constants::Workbenches::Const as WORKBENCHES;
use crate::Surface::RouteRecord::Constants::Extension_Hosts::Const as EXTENSION_HOSTS;
use crate::Surface::RouteRecord::Constants::Transports::Const as TRANSPORTS;
use crate::Surface::RouteRecord::Constants::Invariants::Const as INVARIANTS;
use crate::Surface::RouteRecord::Constants::Presets::Const as PRESETS;
use crate::Surface::RouteRecord::Constants::Profiles::Const as PROFILES;
use crate::Surface::RouteRecord::Constants::Overlays::Const as OVERLAYS;
use crate::Surface::RouteRecord::Row::Struct as Row;
use crate::Surface::RouteRecord::Policy_Row::Struct as Policy_Row;
use crate::Surface::RouteRecord::Invariants::Fn as Invariants;
use crate::Surface::RouteRecord::Combination::Preset::Fn as Preset;
use crate::Surface::RouteRecord::Combination::Compile_For::Fn as Compile_For;
use crate::Surface::RouteRecord::Combination::Validate_Combination::Fn as Validate_Combination;
use crate::Surface::RouteRecord::Named_Rows::Fn as Named_Rows;
use crate::Surface::RouteRecord::Rows::Fn as Rows;
use crate::Surface::RouteRecord::Document::Fn as Document;
