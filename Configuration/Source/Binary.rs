//! # Water::Binary: run the Splash demo or parse VS Code
//!
//! ## What this is
//!
//! Two modes:
//! - `Water <dir>` - the miniature demo (`Water::Example`).
//! - `Water --vscode <repo> <dir>` - parse the real VS Code repository
//!   (`Water::VSCode::Parse`) into `fabric.json` + `dictionary.json`, write a
//!   real Tile for `VSCodeAPI/workspace/openTextDocument`, and print the
//!   report.
//!
//! ## What it refuses
//!
//! - A failing loop pass or parse: exits non-zero with the refusal.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::path::{Path, PathBuf};

fn Walk(Dir:&Path, Out:&mut Vec<PathBuf>) {
	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		if Path.is_dir() {
			Walk(&Path, Out);
		} else {
			Out.push(Path);
		}
	}
}

fn VSCode(Repo:&Path, Root:&Path) {
	match ::Water::VSCode::Parse::Fn(Repo) {
		Ok(Report) => {
			let _ = std::fs::create_dir_all(Root);

			let SurfaceRow:Vec<&str> = Report
				.Fabric
				.Port
				.iter()
				.filter(|Item| Item.Role == ::Water::Role::Enum::Surface)
				.map(|Item| Item.ID.as_str())
				.collect();

			let Fabric = serde_json::json!({
				"counts": {
					"namespaces": Report.Namespaces,
					"declarations": Report.Declarations,
					"members": Report.Members,
					"shapes": Report.Shapes,
					"dollar_methods": Report.DollarMethods,
					"proxy_identifiers": Report.ProxyIdentifiers,
					"register_methods": Report.RegisterMethods,
					"manifests": Report.Manifests,
					"commands": Report.Commands,
					"languages": Report.Languages,
					"grammars": Report.Grammars,
					"menus": Report.Menus,
					"views": Report.Views,
					"configurations": Report.Configurations,
					"activation_events": Report.ActivationEvents,
					"workbench_contribs": Report.WorkbenchContribs,
					"editor_contribs": Report.EditorContribs,
					"platform_dirs": Report.PlatformDirs
				},
				"weaves": Report.Fabric.Weave.iter().map(|Item| Item.ID.clone()).collect::<Vec<_>>(),
				"ports": Report.Fabric.Port.iter().map(|Item| serde_json::json!({
					"id": Item.ID,
					"role": Item.Role.Str(),
					"transports": Item.Transports,
					"techs": Item.Techs
				})).collect::<Vec<_>>(),
				"wires": Report.Fabric.Wire.iter().map(|Item| serde_json::json!({
					"from": Item.From,
					"to": Item.To,
					"transports": Item.Transports
				})).collect::<Vec<_>>()
			});

			let Dictionary = serde_json::json!({ "surfaces": SurfaceRow });

			std::fs::write(
				Root.join("fabric.json"),
				serde_json::to_string_pretty(&Fabric).unwrap_or_default(),
			)
			.ok();
			std::fs::write(
				Root.join("dictionary.json"),
				serde_json::to_string_pretty(&Dictionary).unwrap_or_default(),
			)
			.ok();

			println!("VS Code parsed at {}", Repo.display());
			println!(
				"namespaces={} declarations={} members={} shapes={} $={} \
				 proxy={} $register={}",
				Report.Namespaces,
				Report.Declarations,
				Report.Members,
				Report.Shapes,
				Report.DollarMethods,
				Report.ProxyIdentifiers,
				Report.RegisterMethods
			);
			println!(
				"manifests={} commands={} languages={} grammars={} menus={} \
				 views={} configs={} activation={}",
				Report.Manifests,
				Report.Commands,
				Report.Languages,
				Report.Grammars,
				Report.Menus,
				Report.Views,
				Report.Configurations,
				Report.ActivationEvents
			);
			println!(
				"features: workbench={} editor={} platform={}",
				Report.WorkbenchContribs,
				Report.EditorContribs,
				Report.PlatformDirs
			);
			println!(
				"fabric: ports={} wires={} weaves={}",
				Report.Fabric.Port.len(),
				Report.Fabric.Wire.len(),
				Report.Fabric.Weave.len()
			);

			let SurfaceID = Report
				.Fabric
				.Port
				.iter()
				.find(|Item| Item.ID == "VSCodeAPI/workspace/openTextDocument")
				.or_else(|| {
					Report
						.Fabric
						.Port
						.iter()
						.find(|Item| Item.Role == ::Water::Role::Enum::Surface)
				})
				.map(|Item| Item.ID.clone())
				.unwrap_or_default();

			if !SurfaceID.is_empty() {
				let Wafer = ::Water::Wafer::Struct::New("R3", &SurfaceID);
				let Tile = ::Water::Tile::From::Fn(
					&::Water::Wafer::Transition::Fn(
						&Wafer,
						"Observe",
						"vscode-parse",
					)
					.unwrap_or(Wafer),
				);

				println!(
					"tile {} -> {} digest={}",
					Tile.ID,
					::Water::Repository::Write::Fn(
						&::Water::Repository::Struct::New(Root),
						&Tile
					)
					.unwrap_or_else(|Error| Error),
					Tile.Digest
				);
			}

			let mut Rules:Vec<serde_json::Value> = vec![
				serde_json::json!({ "match": "Node/*", "class": "mechanical", "template": "rust-node", "parity": "recorded" }),
				serde_json::json!({ "match": "ExtHostRPC/*", "class": "mechanical", "template": "relay-row", "parity": "passthrough" }),
				serde_json::json!({ "match": "Example/*", "class": "passthrough", "template": "passthrough", "parity": "recorded" }),
			];

			for Surface in SurfaceRow.iter() {
				let Member = Surface.rsplit('/').next().unwrap_or("");

				let Mechanical = Member.starts_with("show")
					|| Member.starts_with("set")
					|| Member.starts_with("log")
					|| Member.starts_with("warn")
					|| Member.starts_with("error");

				Rules.push(serde_json::json!({
					"match": Surface,
					"class": if Mechanical { "mechanical" } else { "semantic" },
					"template": if Mechanical { "discard-noop" } else { "" },
					"parity": if Mechanical { "nullack" } else { "" }
				}));
			}

			let Promoter = serde_json::json!({ "rules": Rules });

			let Parameters = serde_json::json!({
				"Surface": SurfaceRow,
				"Hook": ["vscode", "builtins", "rpc", "child_process"],
				"Weave": "R3",
				"MaxDepth": 8,
				"MaxEvents": 100000,
				"Flow": "flow"
			});

			std::fs::write(
				Root.join("promoter.json"),
				serde_json::to_string_pretty(&Promoter).unwrap_or_default(),
			)
			.ok();

			std::fs::write(
				Root.join("parameters.json"),
				serde_json::to_string_pretty(&Parameters).unwrap_or_default(),
			)
			.ok();

			println!(
				"wrote {}/fabric.json, dictionary.json, promoter.json, \
				 parameters.json",
				Root.display()
			);
		},

		Err(Error) => {
			eprintln!("VSCode parse refused: {}", Error);

			std::process::exit(1);
		},
	}
}

fn Drain(Targets:&[String], Root:&Path) {
	let Pairs = match ::Water::Shock::MultiDrain::Fn(Targets) {
		Ok(Items) => Items,

		Err(Error) => {
			eprintln!("Drain refused: {}", Error);

			std::process::exit(1);
		},
	};

	let mut Events:Vec<::Water::Event::Struct> = Vec::new();

	let mut PortRow:Vec<::Water::Port::Struct> = Vec::new();

	for (Target, JSON) in Pairs.iter() {
		let Ok(List) = serde_json::from_str::<serde_json::Value>(JSON) else {
			eprintln!("Drain refused: bad JSON from {}", Target);

			std::process::exit(1);
		};

		let Some(Items) = List.as_array() else {
			continue;
		};

		let mut Count = 0usize;

		for Value in Items.iter() {
			let Some(Port) = Value.get("Port").and_then(|Item| Item.as_str())
			else {
				continue;
			};

			let Stack:Vec<String> = Value
				.get("Stack")
				.and_then(|Item| Item.as_array())
				.map(|Items| {
					Items
						.iter()
						.filter_map(|Item| {
							Item.as_str().map(|Text| Text.to_string())
						})
						.collect()
				})
				.unwrap_or_default();

			Events.push(::Water::Event::Struct {
				Port:Port.into(),
				ArgsBytes:Value
					.get("ArgsBytes")
					.and_then(|Item| Item.as_u64())
					.unwrap_or(0) as usize,
				ResultBytes:Value
					.get("ResultBytes")
					.and_then(|Item| Item.as_u64())
					.unwrap_or(0) as usize,
				DurationMS:Value
					.get("DurationMS")
					.and_then(|Item| Item.as_u64())
					.unwrap_or(0),
				Error:Value
					.get("Error")
					.and_then(|Item| Item.as_bool())
					.unwrap_or(false),
				Flow:Value
					.get("Flow")
					.and_then(|Item| Item.as_str())
					.unwrap_or("flow")
					.into(),
				Stack,
			});

			if !PortRow.iter().any(|Item| Item.ID == Port) {
				PortRow.push(::Water::Port::Struct {
					ID:Port.into(),
					Role: ::Water::Role::Enum::Surface,
					Transports:vec!["InProcess".into()],
					Techs:vec!["JS".into(), "Node".into(), "Rust".into()],
					In:vec![],
					Out:vec![],
				});
			}

			Count += 1;
		}

		println!("drained {} event(s) from {}", Count, Target);
	}

	let Fabric = ::Water::Fabric::Struct {
		Port:PortRow,

		Wire:Vec::new(),

		Weave:Vec::new(),
	};

	let Repository = ::Water::Repository::Struct::New(Root);

	match ::Water::Splash::Run::Fn(&Fabric, &Repository, &Events) {
		Ok(Report) => {
			println!("Water from in-memory probe events");

			println!(
				"tiles={} active={} clones={} gap={} profiles={} events={} \
				 receipts={} layers={}",
				Report.Tile,
				Report.Active,
				Report.Clone,
				Report.Gap,
				Report.Profile,
				Report.Events,
				Report.Receipt,
				Report.Layer
			);

			println!("digest={}", Report.Digest);

			let mut Files = Vec::new();

			Walk(Root, &mut Files);

			Files.sort();

			for Item in Files {
				println!(
					"  {}",
					Item.strip_prefix(Root).unwrap_or(&Item).display()
				);
			}
		},

		Err(Error) => {
			eprintln!("Splash refused: {}", Error);

			std::process::exit(1);
		},
	}
}

fn main() {
	let Args:Vec<String> = std::env::args().collect();

	if Args.len() >= 5 && Args[1] == "--environment" {
		match ::Water::Environment::Fn(
			&PathBuf::from(&Args[2]),
			&PathBuf::from(&Args[3]),
			&Args[4],
		) {
			Ok(Count) => {
				println!(
					"environment {} -> {} ({} packages)",
					Args[4], Args[3], Count
				)
			},

			Err(Error) => {
				eprintln!("Environment refused: {}", Error);

				std::process::exit(1);
			},
		}

		return;
	}

	if Args.len() >= 3 && Args[1] == "--typecheck" {
		match ::Water::Typecheck::Fn(&PathBuf::from(&Args[2])) {
			Ok(Output) => {
				println!("typecheck ok: {}", Args[2]);

				if !Output.trim().is_empty() {
					print!("{}", Output);
				}
			},

			Err(Output) => {
				eprintln!("typecheck refused: {}", Args[2]);

				print!("{}", Output);

				std::process::exit(1);
			},
		}

		return;
	}

	if Args.len() >= 4 && Args[1] == "--emit" {
		match ::Water::Emit::Fn(
			&PathBuf::from(&Args[2]),
			&PathBuf::from(&Args[3]),
		) {
			Ok(Count) => {
				println!(
					"emitted {} file(s) -> {}/Configuration/Generated",
					Count, Args[2]
				)
			},

			Err(Error) => {
				eprintln!("Emit refused: {}", Error);

				std::process::exit(1);
			},
		}

		return;
	}

	if Args.len() >= 4 && Args[1] == "--map" {
		match ::Water::Map::Fn(
			&PathBuf::from(&Args[2]),
			&PathBuf::from(&Args[3]),
		) {
			Ok(Count) => {
				println!(
					"mapped {} file(s) -> {}/maps/Mountain.json",
					Count, Args[3]
				)
			},

			Err(Error) => {
				eprintln!("Map refused: {}", Error);

				std::process::exit(1);
			},
		}

		return;
	}

	if Args.len() >= 4 && Args[1] == "--vscode" {
		VSCode(&PathBuf::from(&Args[2]), &PathBuf::from(&Args[3]));

		return;
	}

	if Args.len() >= 4 && Args[1] == "--switch" {
		let Targets:Vec<String> =
			Args[2].split(',').map(|Item| Item.to_string()).collect();

		match ::Water::Shock::Switch::Multi(&Targets, &Args[3]) {
			Ok(Outcomes) => {
				for (Target, Outcome) in Outcomes {
					println!("Switched {} -> {}", Target, Outcome);
				}
			},

			Err(Error) => {
				eprintln!("Switch refused: {}", Error);

				std::process::exit(1);
			},
		}

		return;
	}

	if Args.len() >= 4 && Args[1] == "--drain" {
		let Targets:Vec<String> =
			Args[2].split(',').map(|Item| Item.to_string()).collect();

		Drain(&Targets, &PathBuf::from(&Args[3]));

		return;
	}

	if Args.len() >= 4 && Args[1] == "--shock" {
		let Probe = std::env::var("WATER_PROBE_PATH").unwrap_or_default();

		let Targets:Vec<String> =
			Args[2].split(',').map(|Item| Item.to_string()).collect();

		match ::Water::Shock::Multi::Fn(
			&Targets,
			&PathBuf::from(&Args[3]),
			&Probe,
		) {
			Ok(Outcomes) => {
				for (Target, Outcome) in Outcomes {
					println!("Shock attached to {} -> {}", Target, Outcome);
				}
			},

			Err(Error) => {
				eprintln!("Shock refused: {}", Error);

				std::process::exit(1);
			},
		}

		return;
	}

	let Root = Args
		.get(1)
		.map(PathBuf::from)
		.unwrap_or_else(|| std::env::temp_dir().join("WaterDemo"));

	match ::Water::Example::Fn(&Root) {
		Ok(Report) => {
			println!("Water demo at {}", Root.display());

			println!(
				"tiles={} active={} clones={} gap={} profiles={} events={} \
				 receipts={} layers={}",
				Report.Tile,
				Report.Active,
				Report.Clone,
				Report.Gap,
				Report.Profile,
				Report.Events,
				Report.Receipt,
				Report.Layer
			);

			println!("digest={}", Report.Digest);

			let mut Files = Vec::new();

			Walk(&Root, &mut Files);

			Files.sort();

			for File in Files {
				println!(
					"  {}",
					File.strip_prefix(&Root).unwrap_or(&File).display()
				);
			}
		},

		Err(Error) => {
			eprintln!("Splash refused: {}", Error);

			std::process::exit(1);
		},
	}
}
