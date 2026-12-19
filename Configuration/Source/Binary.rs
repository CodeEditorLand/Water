//! # Water::Binary: the Water CLI (clap)
//!
//! ## Contract
//!
//! - `Cli` MUST parse the Water subcommands with clap: `demo`, `vscode`,
//!   `shock`, `switch`, `drain`, `map`, `emit`, `environment`, `typecheck`,
//!   `surface`, `coverage`, `reverse`, `parity`, `flow`, `selfcheck`, `node`,
//!   `harness` and `node-build`.
//! - An unknown or malformed subcommand MUST be refused by clap before any
//!   subcommand body runs.
//!
//! ## Limits
//!
//! - Argument parsing and dispatch only; each subcommand body is owned by its
//!   own module.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

use std::path::{Path, PathBuf};

use clap::{Parser, Subcommand};

#[path = "Target.rs"]
mod Target;

#[derive(Parser)]
#[command(
	name = "Water",
	version,
	about = "Water - the Splash repository and probes"
)]
struct Cli {
	#[command(subcommand)]
	Command:Command,
}

#[derive(Subcommand)]
enum Command {
	/// Run the miniature demo
	Demo {
		#[arg(default_value = "")]
		Dir:String,
	},
	/// Parse the VS Code tree into fabric/dictionary/promoter/parameters
	#[command(name = "vscode")]
	VSCode { Repo:PathBuf, Dir:PathBuf },
	/// Attach the probe addon silently at the given targets
	Shock { Target:String, Dir:PathBuf },
	/// Switch the probe on/off
	Switch { Target:String, Mode:String },
	/// Drain in-memory events and run Splash
	Drain { Target:String, Dir:PathBuf },
	/// Build the schema surface name map (legacy Mountain arg accepted)
	Map {
		Mountain:PathBuf,
		#[arg(default_value = "")]
		Dir:PathBuf,
	},
	/// Emit the generated tree (+ Override overlay)
	Emit { Mountain:PathBuf, Dir:PathBuf },
	/// Provision an ephemeral pnpm environment
	Environment { Editor:PathBuf, Out:PathBuf, Role:String },
	/// Type-check with tsrs (library)
	Typecheck { Dir:PathBuf },
	/// Generate the FeatureSurface map
	Surface { Common:PathBuf, Mountain:PathBuf, Dir:PathBuf },
	/// Write schema.json from the Editor's VS Code schema files
	Schema { Editor:PathBuf, Dir:PathBuf },
	/// Compute the coverage ledger (declared/emitted/observed/gap)
	#[command(name = "coverage")]
	Coverage { Editor:PathBuf, Dir:PathBuf },
	/// Reverse observed events into Mountain-side stubs (reverse.json)
	Reverse { WaterDir:PathBuf },
	/// Classify replay parity and write parity.json + receipts
	Parity { WaterDir:PathBuf },
	/// Run the fixpoint flow (schema->surface->emit->coverage->reverse->parity)
	/// until digest-stable; `--live` runs the live harness inside each pass
	Flow {
		Editor:PathBuf,
		WaterDir:PathBuf,
		#[arg(long = "max-passes", default_value_t = 8)]
		MaxPasses:u32,
		#[arg(long)]
		Live:bool,
	},
	/// Run the selfcheck gates and write selfcheck.json
	Selfcheck { WaterDir:PathBuf },
	/// Generate GOALS.md metrics from flow, coverage and parity receipts
	Docs { WaterDir:PathBuf, DocsDir:PathBuf },
	/// Apply the Node patch with git2 (and optionally reset the checkout)
	Node {
		Repo:PathBuf,
		Patch:PathBuf,
		#[arg(long)]
		Reset:bool,
	},
	/// Run the live VS Code server harness and write the drained events JSON
	Harness { Editor:PathBuf, WaterDir:PathBuf, Port:u16 },
	/// Apply the Node patch, build Node into Prefix, reset Repo, print node
	#[command(name = "node-build")]
	NodeBuild { Repo:PathBuf, Patch:PathBuf, Prefix:PathBuf },
	/// Classify VS Code API surfaces into policy.json
	Policy { Editor:PathBuf, Out:PathBuf },
}

#[tokio::main]
async fn main() {
	let Cli = Cli::parse();

	match Cli.Command {
		Command::Demo { Dir } => {
			let Root = if Dir.is_empty() {
				Path::new(env!("CARGO_MANIFEST_DIR"))
					.join("Target")
					.join("WaterDemo")
			} else {
				PathBuf::from(Dir)
			};

			match Water::Example::Fn(&Root) {
				Ok(Report) => {
					println!("Water demo at {}", Root.display());
					println!(
						"tiles={} active={} clones={} gap={} profiles={} \
						 events={} receipts={} layers={}",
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

					let Files = Water::Walk::Files(&Root, None);

					for Item in Files {
						println!(
							"  {}",
							Item.strip_prefix(&Root).unwrap_or(&Item).display()
						);
					}
				},

				Err(Error) => {
					eprintln!("Splash refused: {}", Error);
					std::process::exit(1);
				},
			}
		},

		Command::VSCode { Repo, Dir } => {
			// keep the existing implementation in VSCode function below
			VSCode(&Repo, &Dir);
		},

		Command::Shock { Target: TargetArg, Dir } => {
			let Probe = std::env::var("WATER_PROBE_PATH").unwrap_or_default();

			match Water::Shock::Multi::Fn(
				&crate::Target::Fn(&TargetArg),
				&Dir,
				&Probe,
			)
			.await
			{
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
		},

		Command::Switch { Target: TargetArg, Mode } => {
			match Water::Shock::Switch::Multi(
				&crate::Target::Fn(&TargetArg),
				&Mode,
			)
			.await
			{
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
		},

		Command::Drain { Target: TargetArg, Dir } => {
			Drain(&crate::Target::Fn(&TargetArg), &Dir).await;
		},

		Command::Map { Mountain, Dir } => {
			let WaterDir =
				if Dir.as_os_str().is_empty() { Mountain } else { Dir };

			match Water::Map::Fn(&WaterDir) {
				Ok(Count) => {
					println!(
						"mapped {} surface(s) -> {}/Map/Mountain.json",
						Count,
						WaterDir.display()
					)
				},

				Err(Error) => {
					eprintln!("Map refused: {}", Error);
					std::process::exit(1);
				},
			}
		},

		Command::Emit { Mountain, Dir } => {
			match Water::Emit::Fn(&Mountain, &Dir) {
				Ok(Count) => {
					println!(
						"emitted {} file(s) -> {}/Configuration/Generated",
						Count,
						Mountain.display()
					)
				},

				Err(Error) => {
					eprintln!("Emit refused: {}", Error);
					std::process::exit(1);
				},
			}
		},

		Command::Environment { Editor, Out, Role } => {
			match Water::Environment::Fn(&Editor, &Out, &Role) {
				Ok(Count) => {
					println!(
						"environment {} -> {} ({} packages)",
						Role,
						Out.display(),
						Count
					)
				},

				Err(Error) => {
					eprintln!("Environment refused: {}", Error);
					std::process::exit(1);
				},
			}
		},

		Command::Typecheck { Dir } => {
			match Water::Typecheck::Fn(&Dir) {
				Ok(Output) => {
					println!("typecheck ok: {}", Dir.display());

					if !Output.trim().is_empty() {
						print!("{}", Output);
					}
				},

				Err(Output) => {
					eprintln!("typecheck refused: {}", Dir.display());
					print!("{}", Output);
					std::process::exit(1);
				},
			}
		},

		Command::Surface { Common, Mountain, Dir } => {
			match Water::Surface::Fn(&Common, &Mountain, &Dir) {
				Ok(Count) => {
					println!(
						"surface map {} variant(s) -> \
						 {}/Generated/Water/ILanguageFeaturesService.rs",
						Count,
						Dir.display()
					)
				},

				Err(Error) => {
					eprintln!("Surface refused: {}", Error);
					std::process::exit(1);
				},
			}
		},

		Command::Coverage { Editor, Dir } => {
			match Coverage::Coverage::Fn(&Dir, &Editor) {
				Ok(Value) => {
					let Counts =
						Value.get("counts").cloned().unwrap_or_default();

					println!(
						"coverage declared={} emitted={} observed={} gap={} \
						 -> {}/coverage.json",
						Counts
							.get("declared")
							.and_then(|Item| Item.as_u64())
							.unwrap_or(0),
						Counts
							.get("emitted")
							.and_then(|Item| Item.as_u64())
							.unwrap_or(0),
						Counts
							.get("observed")
							.and_then(|Item| Item.as_u64())
							.unwrap_or(0),
						Counts
							.get("gap")
							.and_then(|Item| Item.as_u64())
							.unwrap_or(0),
						Dir.display()
					);
				},

				Err(Error) => {
					eprintln!("Coverage refused: {}", Error);
					std::process::exit(1);
				},
			}
		},

		Command::Reverse { WaterDir } => {
			match Reverse::Reverse::Fn(&WaterDir) {
				Ok(Value) => {
					let Counts =
						Value.get("counts").cloned().unwrap_or_default();

					let Field = |Name:&str| {
						Counts
							.get(Name)
							.and_then(|Item| Item.as_u64())
							.unwrap_or(0)
					};

					println!(
						"reverse declared={} observed={} emitted={} \
						 declared_only={} unmatched={} artifacts={} -> \
						 {}/reverse.json",
						Field("declared"),
						Field("observed"),
						Field("emitted"),
						Field("declared_only"),
						Field("unmatched"),
						Field("artifacts"),
						WaterDir.display()
					);
				},

				Err(Error) => {
					eprintln!("Reverse refused: {}", Error);
					std::process::exit(1);
				},
			}
		},

		Command::Parity { WaterDir } => {
			match Parity::Parity::Fn(&WaterDir) {
				Ok(Value) => {
					let Counts =
						Value.get("counts").cloned().unwrap_or_default();

					let Field = |Name:&str| {
						Counts
							.get(Name)
							.and_then(|Item| Item.as_u64())
							.unwrap_or(0)
					};

					println!(
						"parity declared={} observed={} unexercised={} \
						 match={} mismatch={} expected={} -> {}/parity.json",
						Field("declared"),
						Field("observed"),
						Field("unexercised"),
						Field("match"),
						Field("mismatch"),
						Field("expected"),
						WaterDir.display()
					);
				},

				Err(Error) => {
					eprintln!("Parity refused: {}", Error);
					std::process::exit(1);
				},
			}
		},

		Command::Flow { Editor, WaterDir, MaxPasses, Live } => {
			let Outcome = if Live {
				Flow::Flow::Live(&Editor, &WaterDir, MaxPasses)
			} else {
				Flow::Flow::Fn(&Editor, &WaterDir, MaxPasses)
			};

			match Outcome {
				Ok(Value) => {
					let Passes = Value
						.get("passes")
						.and_then(|Item| Item.as_array())
						.cloned()
						.unwrap_or_default();

					let Stable = Value
						.get("stable")
						.and_then(|Item| Item.as_bool())
						.unwrap_or(false);

					let Digest = Passes
						.last()
						.and_then(|Item| Item.get("digest"))
						.and_then(|Item| Item.as_str())
						.unwrap_or("");

					println!(
						"flow stable={} passes={} max_passes={} live={} \
						 digest={} -> {}/flow.json",
						Stable,
						Passes.len(),
						MaxPasses,
						Live,
						Digest,
						WaterDir.display()
					);

					for Item in Passes.iter() {
						let Number = Item
							.get("pass")
							.and_then(|Item| Item.as_u64())
							.unwrap_or(0);

						let Digest = Item
							.get("digest")
							.and_then(|Item| Item.as_str())
							.unwrap_or("");

						let Coverage =
							Item.get("coverage").cloned().unwrap_or_default();

						let Parity =
							Item.get("parity").cloned().unwrap_or_default();

						let Field = |Value:&serde_json::Value, Name:&str| {
							Value
								.get(Name)
								.and_then(|Item| Item.as_u64())
								.unwrap_or(0)
						};

						println!(
							"  pass {} digest={} coverage declared={} \
							 observed={} gap={} parity match={} mismatch={} \
							 expected={} unexercised={}",
							Number,
							Digest,
							Field(&Coverage, "declared"),
							Field(&Coverage, "observed"),
							Field(&Coverage, "gap"),
							Field(&Parity, "match"),
							Field(&Parity, "mismatch"),
							Field(&Parity, "expected"),
							Field(&Parity, "unexercised")
						);

						if let Some(Live_Item) = Item.get("live") {
							let Events = Field(Live_Item, "events");

							let Exit = Live_Item
								.get("exit")
								.and_then(|Item| Item.as_str())
								.unwrap_or("");

							println!(
								"  pass {} live events={} exit={}",
								Number, Events, Exit
							);
						}
					}
				},

				Err(Error) => {
					eprintln!("Flow refused: {}", Error);
					std::process::exit(1);
				},
			}
		},

		Command::Docs { WaterDir, DocsDir } => {
			match Flow::Flow::Docs::Fn(&WaterDir, &DocsDir) {
				Ok(Value) => {
					let Digest = Value
						.get("digest")
						.and_then(|Item| Item.as_str())
						.unwrap_or("");

					println!(
						"docs digest={} -> {}/GOALS.md",
						Digest,
						DocsDir.display()
					);
				},

				Err(Error) => {
					eprintln!("Docs refused: {}", Error);
					std::process::exit(1);
				},
			}
		},

		Command::Selfcheck { WaterDir } => {
			match Flow::Selfcheck::Fn(&WaterDir) {
				Ok(Value) => {
					let Ok_Flag = Value
						.get("ok")
						.and_then(|Item| Item.as_bool())
						.unwrap_or(false);

					let Checks = Value
						.get("checks")
						.and_then(|Item| Item.as_array())
						.cloned()
						.unwrap_or_default();

					println!(
						"selfcheck ok={} checks={} -> {}/selfcheck.json",
						Ok_Flag,
						Checks.len(),
						WaterDir.display()
					);

					for Item in Checks.iter() {
						let Name = Item
							.get("name")
							.and_then(|Item| Item.as_str())
							.unwrap_or("");

						let Passed = Item
							.get("ok")
							.and_then(|Item| Item.as_bool())
							.unwrap_or(false);

						let Detail = Item
							.get("detail")
							.and_then(|Item| Item.as_str())
							.unwrap_or("");

						println!(
							"  [{}] {}: {}",
							if Passed { "ok" } else { "fail" },
							Name,
							Detail
						);
					}

					if !Ok_Flag {
						std::process::exit(1);
					}
				},

				Err(Error) => {
					eprintln!("Selfcheck refused: {}", Error);
					std::process::exit(1);
				},
			}
		},

		Command::Schema { Editor, Dir } => {
			let LanguageFeatures = Editor
				.join("src")
				.join("vs")
				.join("editor")
				.join("common")
				.join("services")
				.join("languageFeatures.ts");
			let ExtHost = Editor
				.join("src")
				.join("vs")
				.join("workbench")
				.join("api")
				.join("common")
				.join("extHost.api.impl.ts");

			match Schema::Schema::Fn(&LanguageFeatures, &ExtHost, &Dir) {
				Ok(Count) => {
					println!(
						"schema {} declaration(s) -> {}/schema.json",
						Count,
						Dir.display()
					)
				},

				Err(Error) => {
					eprintln!("Schema refused: {}", Error);
					std::process::exit(1);
				},
			}
		},

		Command::Node { Repo, Patch, Reset } => {
			match Water::Node::Apply(&Repo, &Patch) {
				Ok(()) => {
					println!("node patch applied: {}", Repo.display());

					if Reset {
						match Water::Node::Reset(&Repo) {
							Ok(()) => {
								println!(
									"node checkout reset: {}",
									Repo.display()
								)
							},

							Err(Error) => {
								eprintln!("Node reset refused: {}", Error);
								std::process::exit(1);
							},
						}
					}
				},

				Err(Error) => {
					eprintln!("Node refused: {}", Error);
					std::process::exit(1);
				},
			}
		},

		Command::Harness { Editor, WaterDir, Port } => {
			match Harness::Harness::Fn(&Editor, &WaterDir, Port).await {
				Ok(Value) => {
					let Count = Value
						.get("events")
						.and_then(|Item| Item.as_array())
						.map(|Items| Items.len())
						.unwrap_or(0);

					let Target = Value
						.get("targets")
						.and_then(|Item| Item.as_array())
						.map(|Items| Items.len())
						.unwrap_or(0);

					let ServerRoot = Value
						.get("serverRoot")
						.and_then(|Item| Item.as_str())
						.unwrap_or("");

					let Path = WaterDir.join("Harness").join("events.json");

					match Water::JSON::Write(&Path, &Value) {
						Ok(()) => {
							let Summary = serde_json::json!({
								"events": Count,
								"eventsPath": Path.to_string_lossy(),
								"port": Port,
								"serverRoot": ServerRoot,
								"targets": Target,
							});

							println!("{}", Summary);
						},

						Err(Error) => {
							eprintln!(
								"Harness refused: Events_Write_Failed: {}",
								Error
							);
							std::process::exit(1);
						},
					}
				},

				Err(Error) => {
					eprintln!("Harness refused: {}", Error);
					std::process::exit(1);
				},
			}
		},

		Command::Policy { Editor, Out } => {
			match Policy::Policy::Fn(&Editor, &Out) {
				Ok(Value) => {
					let Counts =
						Value.get("counts").cloned().unwrap_or_default();

					let Total = Counts
						.get("total")
						.and_then(|Item| Item.as_u64())
						.unwrap_or(0);

					let Effects =
						Counts.get("effects").cloned().unwrap_or_default();

					let Strategies =
						Counts.get("strategies").cloned().unwrap_or_default();

					println!(
						"policy {} surface(s) effects={} strategies={} -> \
						 {}/policy.json",
						Total,
						Effects,
						Strategies,
						Out.display()
					);
				},

				Err(Error) => {
					eprintln!("Policy refused: {}", Error);
					std::process::exit(1);
				},
			}
		},

		Command::NodeBuild { Repo, Patch, Prefix } => {
			let Outcome = tokio::task::spawn_blocking(move || {
				Node::Build::Fn(&Repo, &Patch, &Prefix)
			})
			.await;

			match Outcome {
				Ok(Ok(Binary)) => {
					println!("node built: {}", Binary.display());
				},

				Ok(Err(Error)) => {
					eprintln!("Node build refused: {}", Error);
					std::process::exit(1);
				},

				Err(Error) => {
					eprintln!("Node build refused: Task_Failed: {}", Error);
					std::process::exit(1);
				},
			}
		},
	}
}

fn VSCode(Repo:&Path, Root:&Path) {
	let Report = match Water::VSCode::Parse::Fn(Repo) {
		Ok(Item) => Item,

		Err(Error) => {
			eprintln!("VSCode parse refused: {}", Error);
			std::process::exit(1);
		},
	};

	let _ = Water::File::Ensure(Root);

	let SurfaceRow:Vec<&str> = Report
		.Fabric
		.Port
		.iter()
		.filter(|Item| Item.Role == Water::Role::Enum::Surface)
		.map(|Item| Item.ID.as_str())
		.collect();
	let Dictionary = serde_json::json!({ "surfaces": SurfaceRow });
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

		Rules.push(serde_json::json!({ "class": if Mechanical { "mechanical" } else { "semantic" }, "match": Surface, "parity": if Mechanical { "nullack" } else { "" }, "template": if Mechanical { "discard-noop" } else { "" } }));
	}

	let Promoter = serde_json::json!({ "rules": Rules });

	let Parameters = serde_json::json!({ "Flow": "flow", "Hook": ["vscode", "builtins", "rpc", "child_process"], "MaxDepth": 8, "MaxEvents": 100000, "Surface": SurfaceRow, "Weave": "R3" });

	let FabricJSON = serde_json::json!({ "members": Report.Members, "namespaces": Report.Namespaces, "ports": Report.Fabric.Port.len(), "shapes": Report.Shapes, "weaves": Report.Fabric.Weave.len(), "wires": Report.Fabric.Wire.len() });

	let _ = Water::JSON::Write(&Root.join("fabric.json"), &FabricJSON);

	let _ = Water::JSON::Write(&Root.join("dictionary.json"), &Dictionary);

	let _ = Water::JSON::Write(&Root.join("promoter.json"), &Promoter);

	let _ = Water::JSON::Write(&Root.join("parameters.json"), &Parameters);

	let SurfaceID = SurfaceRow
		.iter()
		.find(|Item| **Item == "VSCodeAPI/workspace/openTextDocument")
		.or_else(|| SurfaceRow.first())
		.map(|Item| Item.to_string())
		.unwrap_or_default();

	if !SurfaceID.is_empty() {
		let Wafer = Water::Wafer::Struct::New("R3", &SurfaceID);

		let Wafer =
			Water::Wafer::Transition::Fn(&Wafer, "Observe", "vscode-parse")
				.unwrap_or(Wafer);

		let Tile = Water::Tile::From::Fn(&Wafer);

		let Repository = Water::Repository::Struct::New(Root);

		let Outcome = Water::Repository::Write::Fn(&Repository, &Tile)
			.unwrap_or_else(|Error| Error);

		println!("tile {} -> {} digest={}", Tile.ID, Outcome, Tile.Digest);
	}

	println!(
		"wrote {}/dictionary.json, promoter.json, parameters.json",
		Root.display()
	);
}

async fn Drain(Target:&[String], Root:&Path) {
	let Pairs = match Water::Shock::MultiDrain::Fn(Target).await {
		Ok(Items) => Items,

		Err(Error) => {
			eprintln!("Drain refused: {}", Error);

			std::process::exit(1);
		},
	};

	let mut Events:Vec<Water::Event::Struct> = Vec::new();

	let mut PortRow:Vec<Water::Port::Struct> = Vec::new();

	for (Target, JSONText) in Pairs.iter() {
		let Ok(List) = Water::JSON::Parse(JSONText) else {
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

			Events.push(Water::Event::Struct {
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
				PortRow.push(Water::Port::Struct {
					ID:Port.into(),
					Role:Water::Role::Enum::Surface,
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

	let Fabric = Water::Fabric::Struct {
		Port:PortRow,

		Wire:Vec::new(),

		Weave:Vec::new(),
	};

	let Repository = Water::Repository::Struct::New(Root);

	match Water::Splash::Run::Fn(&Fabric, &Repository, &Events) {
		Ok(Report) => {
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
		},

		Err(Error) => {
			eprintln!("Splash refused: {}", Error);

			std::process::exit(1);
		},
	}
}

#[cfg(test)]
mod Tests {
	use super::*;

	#[test]
	fn Flow_Parses_Live_Flag() {
		let Cli = Cli::try_parse_from([
			"Water", "flow", "Editor", "WaterDir", "--live",
		])
		.expect("parse flow --live");

		match Cli.Command {
			Command::Flow { Editor, WaterDir, MaxPasses, Live } => {
				assert_eq!(Editor, PathBuf::from("Editor"));

				assert_eq!(WaterDir, PathBuf::from("WaterDir"));

				assert_eq!(MaxPasses, 8);

				assert!(Live);
			},

			_ => panic!("expected flow command"),
		}
	}

	#[test]
	fn Flow_Live_Defaults_Off() {
		let Cli = Cli::try_parse_from(["Water", "flow", "Editor", "WaterDir"])
			.expect("parse flow");

		match Cli.Command {
			Command::Flow { MaxPasses, Live, .. } => {
				assert_eq!(MaxPasses, 8);

				assert!(!Live);
			},

			_ => panic!("expected flow command"),
		}
	}

	#[test]
	fn Flow_Parses_Live_With_Max_Passes() {
		let Cli = Cli::try_parse_from([
			"Water",
			"flow",
			"Editor",
			"WaterDir",
			"--max-passes",
			"1",
			"--live",
		])
		.expect("parse flow --max-passes 1 --live");

		match Cli.Command {
			Command::Flow { MaxPasses, Live, .. } => {
				assert_eq!(MaxPasses, 1);

				assert!(Live);
			},

			_ => panic!("expected flow command"),
		}
	}
}
