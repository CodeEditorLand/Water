//! # Policy::Surface::RouteRecord::Rows: Rows
//!
//! ## Contract
//!
//! - `Rows() -> Vec<Row>` enumerates every named route `R1`-`R43`, the full
//!   `Shell(4) x Workbench(6) x ExtensionHost(5) x Transport(9)` combination
//!   grid (all `1080` rows; `120` valid and `960` invalid with the exact
//!   `Invalid_Route: <Field>=<value>: <reason>` invariant refusal), every
//!   Mountain `Route.rs` profile (`39`) and every `.env.Land.*` overlay (`13`).
//!   Rows are sorted by `ID` and no configuration is discarded.

pub fn Fn() -> Vec<Row> {
	let mut Out:Vec<Row> = Named_Rows();

	for Shell in SHELLS {
		for Workbench in WORKBENCHES {
			for ExtensionHost in EXTENSION_HOSTS {
				for Transport in TRANSPORTS {
					let Compile =
						Compile_For(Shell, Workbench, ExtensionHost, Transport);

					let (Status, Reason) =
						match Validate_Combination(
							Shell,
							Workbench,
							ExtensionHost,
							Transport,
						) {
							Ok(()) => (
								"Valid".to_string(),
								"valid route combination under Route-Matrix \
								 invariants"
									.to_string(),
							),

							Err(Error) => ("Invalid".to_string(), Error),
						};

					Out.push(Row {
						ID:format!(
							"Combination/{}/{}/{}/{}",
							Shell, Workbench, ExtensionHost, Transport
						),
						Kind:"Combination".to_string(),
						Route:"Combination".to_string(),
						Shell:Shell.to_string(),
						Workbench:Workbench.to_string(),
						ExtensionHost:ExtensionHost.to_string(),
						Transport:Transport.to_string(),
						Compile,
						Status:Status.clone(),
						Reason,
						Evidence:if Status == "Valid" {
							"Variants-2026-12-18.md §8".to_string()
						} else {
							"Route-Matrix-2026-12-18.md §4 invariants"
								.to_string()
						},
					});
				}
			}
		}
	}

	for (Name, Preset_Name) in PROFILES {
		let (Shell, Workbench, ExtensionHost, Transport, Compile) =
			Preset(Preset_Name).unwrap_or(("", "", "", "", ""));

		Out.push(Row {
			ID:format!("Profile/{}", Name),
			Kind:"Profile".to_string(),
			Route:Preset_Name.to_string(),
			Shell:Shell.to_string(),
			Workbench:Workbench.to_string(),
			ExtensionHost:ExtensionHost.to_string(),
			Transport:Transport.to_string(),
			Compile:Compile.to_string(),
			Status:"Valid".to_string(),
			Reason:format!("profile maps to preset {}; preserved", Preset_Name),
			Evidence:"Mountain/Configuration/Source/Route.rs PROFILES"
				.to_string(),
		});
	}

	for (Name, Implied) in OVERLAYS {
		let (
			Route,
			Shell,
			Workbench,
			ExtensionHost,
			Transport,
			Compile,
			Reason,
		) = match Implied.and_then(Preset) {
			Some((Shell, Workbench, ExtensionHost, Transport, Compile)) => {
				(
					Implied.unwrap_or("Unchanged").to_string(),
					Shell.to_string(),
					Workbench.to_string(),
					ExtensionHost.to_string(),
					Transport.to_string(),
					Compile.to_string(),
					format!(
						"route-relevant overlay maps to preset {}; preserved",
						Implied.unwrap_or("")
					),
				)
			},

			None => {
				(
					"Unchanged".to_string(),
					String::new(),
					String::new(),
					String::new(),
					String::new(),
					String::new(),
					"tier-only overlay; route unchanged; preserved".to_string(),
				)
			},
		};

		Out.push(Row {
			ID:format!("Overlay/{}", Name),
			Kind:"Overlay".to_string(),
			Route,
			Shell,
			Workbench,
			ExtensionHost,
			Transport,
			Compile,
			Status:"Valid".to_string(),
			Reason,
			Evidence:format!(".env.Land.{}", Name),
		});
	}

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
use crate::Surface::RouteRecord::Policy_Rows::Fn as Policy_Rows;
use crate::Surface::RouteRecord::Document::Fn as Document;
