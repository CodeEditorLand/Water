//! # CLI::Run: the one dispatcher
//!
//! ## Contract
//!
//! - `Fn(Verb: Option<Enum>) -> Result<(), String>`: dispatch each parsed verb
//!   to the module that owns it; `None` returns `Ok(())` without doing
//!   anything.
//! - `MUST` refuse frozen generation verbs (`Emit` without `--Check`, `Flow`
//!   and `Harness`) before dispatch through `CLI::Freeze::Check` (mechanism:
//!   the first statement in `Fn`).
//! - `MUST` cover every `CLI::Verb::Enum` variant with a named arm (mechanism:
//!   exhaustive `match`).
//! - Refuses a verb failure by returning it (mechanism: `anyhow::Result`);
//!   `Main` prints `Error: <cause>` and exits 1.
//!
//! ## Limits
//!
//! - Does not own verb behaviour; the generator, harness and probe crates do.
//! - Does not own the generation freeze; `CLI::Freeze` owns it.
//!
//! Because: an exhaustive `match` over `CLI::Verb::Enum` means a new verb
//! cannot be parsed and then silently ignored.

#[path = "Run/Drain.rs"]
pub mod Drain;

#[path = "Run/VSCode.rs"]
pub mod VSCode;

#[path = "Run/Collect.rs"]
mod Collect;

#[path = "Run/Compare_Tree.rs"]
mod Compare_Tree;

#[path = "Run/Emit_Check.rs"]
mod Emit_Check;

/// Dispatch one parsed verb to the module that owns it.
///
/// # Errors
///
/// Returns the selected verb's error message.
pub async fn Fn(Verb:Option<Enum>) -> Result<(), String> {
	if let Some(Current) = Verb.as_ref() {
		crate::CLI::Freeze::Check(Current)?;
	}

	match Verb {
		Some(Enum::Demo { Dir }) => {
			let Root = match Dir {
				Some(Dir) => Dir,

				None => {
					Path::new(env!("CARGO_MANIFEST_DIR"))
						.join("Target")
						.join("WaterDemo")
				},
			};

			match crate::Example::Fn(&Root) {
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

					let Files = Hosted::Walk::Files::Fn(&Root, None);

					for Item in Files {
						println!(
							"  {}",
							Item.strip_prefix(&Root).unwrap_or(&Item).display()
						);
					}

					Ok(())
				},

				Err(Error) => Err(format!("Splash refused: {}", Error)),
			}
		},

		Some(Enum::VSCode { Repo, Dir }) => VSCode::Fn(&Repo, &Dir),

		Some(Enum::Shock { Target: TargetArg, Dir }) => {
			let Probe = Hosted::Environment::Typed::ReadWaterProbePath()
				.unwrap_or_default();

			match Shock::Shock::Multi::Fn(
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

					Ok(())
				},

				Err(Error) => Err(format!("Shock refused: {}", Error)),
			}
		},

		Some(Enum::Switch { Target: TargetArg, Mode }) => {
			match Shock::Shock::Switch::Multi::Fn(
				&crate::Target::Fn(&TargetArg),
				&Mode,
			)
			.await
			{
				Ok(Outcomes) => {
					for (Target, Outcome) in Outcomes {
						println!("Switched {} -> {}", Target, Outcome);
					}

					Ok(())
				},

				Err(Error) => Err(format!("Switch refused: {}", Error)),
			}
		},

		Some(Enum::Drain { Target: TargetArg, Dir }) => {
			Drain::Fn(&crate::Target::Fn(&TargetArg), &Dir).await
		},

		Some(Enum::Map { WaterDir }) => {
			match Map::Map::Fn(&WaterDir) {
				Ok(Count) => {
					println!(
						"mapped {} surface(s) -> {}/Map/Mountain.json",
						Count,
						WaterDir.display()
					);

					Ok(())
				},

				Err(Error) => Err(format!("Map refused: {}", Error)),
			}
		},

		Some(Enum::Dictionary { WaterDir }) => {
			match Core::Input::Dictionary::Augment::Fn(&WaterDir) {
				Ok(Count) => {
					println!(
						"augmented dictionary to {} surface(s) -> \
						 {}/Dictionary.json",
						Count,
						WaterDir.display()
					);

					Ok(())
				},

				Err(Error) => Err(format!("Dictionary refused: {}", Error)),
			}
		},

		Some(Enum::SurfaceTable { WaterDir }) => {
			match Core::Surface::Artifact::Table::Fn(&WaterDir) {
				Ok(Count) => {
					println!(
						"surface table {} row(s) -> \
						 {}/SurfaceTable.json",
						Count,
						WaterDir.display()
					);

					Ok(())
				},

				Err(Error) => Err(format!("SurfaceTable refused: {}", Error)),
			}
		},

		Some(Enum::Emit { Mountain, WaterDir, Check }) => {
			match Check {
				true => Emit_Check::Fn(&Mountain, &WaterDir),

				false => {
					match Emit::Emit::Fn(&Mountain, &WaterDir) {
						Ok(Count) => {
							println!(
								"emitted {} file(s) -> {}/{}",
								Count,
								Mountain.display(),
								Emit::Tree::For::Fn("Mountain")
									.map(|Contract| Contract.Generated)
									.unwrap_or("Configuration/Generated/Water")
							);

							Ok(())
						},

						Err(Error) => Err(format!("Emit refused: {}", Error)),
					}
				},
			}
		},

		Some(Enum::Environment { Editor, Out, Role }) => {
			match Environment::Environment::Fn(&Editor, &Out, &Role) {
				Ok(Count) => {
					println!(
						"environment {} -> {} ({} packages)",
						Role,
						Out.display(),
						Count
					);

					Ok(())
				},

				Err(Error) => Err(format!("Environment refused: {}", Error)),
			}
		},

		Some(Enum::Typecheck { Path: Dir }) => {
			match Typecheck::Typecheck::Fn::Fn(&Dir) {
				Ok(Output) => {
					println!("typecheck ok: {}", Dir.display());

					if !Output.trim().is_empty() {
						print!("{}", Output);
					}

					Ok(())
				},

				Err(Output) => {
					Err(format!(
						"typecheck refused: {}: {}",
						Dir.display(),
						Output
					))
				},
			}
		},

		Some(Enum::Surface { Common, Mountain, WaterDir }) => {
			match Surface::Surface::Fn::Fn(&Common, &Mountain, &WaterDir) {
				Ok(Count) => {
					println!(
						"surface map {} variant(s) -> \
						 {}/Generated/Water/ILanguageFeaturesService.rs",
						Count,
						WaterDir.display()
					);

					Ok(())
				},

				Err(Error) => Err(format!("Surface refused: {}", Error)),
			}
		},

		Some(Enum::Schema { Editor, WaterDir }) => {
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

			match Schema::Schema::Operation::Fn::Fn(
				&LanguageFeatures,
				&ExtHost,
				&WaterDir,
			) {
				Ok(Count) => {
					println!(
						"schema {} declaration(s) -> {}/Schema.json",
						Count,
						WaterDir.display()
					);

					Ok(())
				},

				Err(Error) => Err(format!("Schema refused: {}", Error)),
			}
		},

		Some(Enum::Coverage { Editor, WaterDir }) => {
			match Coverage::Coverage::Fn(&WaterDir, &Editor) {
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
						"coverage declared={} emitted={} observed={} gap={} \
						 -> {}/Coverage.json",
						Field("declared"),
						Field("emitted"),
						Field("observed"),
						Field("gap"),
						WaterDir.display()
					);

					Ok(())
				},

				Err(Error) => Err(format!("Coverage refused: {}", Error)),
			}
		},

		Some(Enum::Route { WaterDir, Promote }) => {
			if Promote {
				return match Flow::Promotion::Fn(&WaterDir) {
					Ok(Value) => {
						let Field = |Name:&str| {
							Value
								.get(Name)
								.and_then(|Item| Item.as_u64())
								.unwrap_or(0)
						};

						println!(
							"route {} -> promotion promoted {} ProductTile {} \
							 total {} -> {}/RouteState.json",
							Hosted::JSON::Field::Str::Fn(&Value, "gate")
								.unwrap_or(""),
							Field("promoted"),
							Field("productTile"),
							Field("total"),
							WaterDir.display()
						);

						Ok(())
					},

					Err(Error) => Err(format!("Route refused: {}", Error)),
				};
			}

			match Coverage::Coverage::Gate::Check::Fn(&WaterDir) {
				Ok(Detail) => {
					println!("{}", Detail);

					Ok(())
				},

				Err(Error) => Err(format!("Route refused: {}", Error)),
			}
		},

		Some(Enum::Corroborate { WaterDir }) => {
			match Flow::Corroboration::Fn::Fn(&WaterDir) {
				Ok(Value) => {
					println!(
						"corroboration {} row(s) -> {}/Corroboration.json",
						Value.as_array().map(|Items| Items.len()).unwrap_or(0),
						WaterDir.display()
					);

					Ok(())
				},

				Err(Error) => Err(format!("Corroborate refused: {}", Error)),
			}
		},

		Some(Enum::RouteState { WaterDir }) => {
			match Flow::RouteState::Fn::Fn(&WaterDir) {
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
						"routeState total {} DriverCandidate {} Observed {} \
						 Classified {} Corroborated {} ProductTile {} Gap {} \
						 -> {}/RouteState.json",
						Field("total"),
						Field("DriverCandidate"),
						Field("Observed"),
						Field("Classified"),
						Field("Corroborated"),
						Field("ProductTile"),
						Field("Gap"),
						WaterDir.display()
					);

					Ok(())
				},

				Err(Error) => Err(format!("RouteState refused: {}", Error)),
			}
		},

		Some(Enum::Routes { WaterDir }) => {
			match Flow::RouteRecord::Fn(&WaterDir) {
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
						"routes total {} routes {} combinations {} valid {} \
						 invalid {} gate {} profiles {} overlays {} -> \
						 {}/Routes.json",
						Field("total"),
						Field("routes"),
						Field("combinations"),
						Field("valid"),
						Field("invalid"),
						Field("gate"),
						Field("profiles"),
						Field("overlays"),
						WaterDir.display()
					);

					Ok(())
				},

				Err(Error) => Err(format!("Routes refused: {}", Error)),
			}
		},

		Some(Enum::Reverse { WaterDir }) => {
			match Reverse::Reverse::Fn::Fn(&WaterDir) {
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
						 {}/Reverse.json",
						Field("declared"),
						Field("observed"),
						Field("emitted"),
						Field("declared_only"),
						Field("unmatched"),
						Field("artifacts"),
						WaterDir.display()
					);

					Ok(())
				},

				Err(Error) => Err(format!("Reverse refused: {}", Error)),
			}
		},

		Some(Enum::Parity { WaterDir }) => {
			match Parity::Parity::Fn::Fn::Fn(&WaterDir) {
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
						 match={} mismatch={} expected={} -> {}/Parity.json",
						Field("declared"),
						Field("observed"),
						Field("unexercised"),
						Field("match"),
						Field("mismatch"),
						Field("expected"),
						WaterDir.display()
					);

					Ok(())
				},

				Err(Error) => Err(format!("Parity refused: {}", Error)),
			}
		},

		Some(Enum::Flow { Editor, WaterDir, MaxPasses, Live }) => {
			match if Live {
				Flow::Flow::Entry::Live::Fn(&Editor, &WaterDir, MaxPasses)
			} else {
				Flow::Flow::Entry::Fn::Fn(&Editor, &WaterDir, MaxPasses)
			} {
				Ok(Value) => {
					let Passes = Value
						.get("passes")
						.and_then(|Item| Item.as_array())
						.cloned()
						.unwrap_or_default();

					let Digest = Passes
						.last()
						.and_then(|Item| Item.get("digest"))
						.and_then(|Item| Item.as_str())
						.unwrap_or("");

					println!(
						"flow stable={} passes={} max_passes={} live={} \
						 digest={} -> {}/Flow.json",
						Value
							.get("stable")
							.and_then(|Item| Item.as_bool())
							.unwrap_or(false),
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

						let Digest =
							Hosted::JSON::Field::Str::Fn(Item, "digest")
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
							let Exit =
								Hosted::JSON::Field::Str::Fn(Live_Item, "exit")
									.unwrap_or("");

							println!(
								"  pass {} live events={} exit={}",
								Number,
								Field(Live_Item, "events"),
								Exit
							);
						}
					}

					Ok(())
				},

				Err(Error) => Err(format!("Flow refused: {}", Error)),
			}
		},

		Some(Enum::Selfcheck { WaterDir }) => {
			match Flow::Selfcheck::Fn::Fn(&WaterDir) {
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
						"selfcheck ok={} checks={} -> {}/Selfcheck.json",
						Ok_Flag,
						Checks.len(),
						WaterDir.display()
					);

					for Item in Checks.iter() {
						let Name = Hosted::JSON::Field::Str::Fn(Item, "name")
							.unwrap_or("");

						let Detail =
							Hosted::JSON::Field::Str::Fn(Item, "detail")
								.unwrap_or("");

						println!(
							"  [{}] {}: {}",
							if Item
								.get("ok")
								.and_then(|Item| Item.as_bool())
								.unwrap_or(false)
							{
								"ok"
							} else {
								"fail"
							},
							Name,
							Detail
						);
					}

					match Ok_Flag {
						true => Ok(()),

						false => {
							Err(format!(
								"Selfcheck failed: one or more gates did not \
								 pass"
							))
						},
					}
				},

				Err(Error) => Err(format!("Selfcheck refused: {}", Error)),
			}
		},

		Some(Enum::Docs { WaterDir, DocsDir }) => {
			match Flow::Flow::Docs::Fn(&WaterDir, &DocsDir) {
				Ok(Value) => {
					println!(
						"docs digest={} -> {}/GOALS.md",
						Hosted::JSON::Field::Str::Fn(&Value, "digest")
							.unwrap_or(""),
						DocsDir.display()
					);

					Ok(())
				},

				Err(Error) => Err(format!("Docs refused: {}", Error)),
			}
		},

		Some(Enum::Node { Repo, Patch, Reset }) => {
			match crate::Node::Apply::Fn(&Repo, &Patch) {
				Ok(()) => {
					println!("node patch applied: {}", Repo.display());

					if Reset {
						match crate::Node::Reset::Fn(&Repo) {
							Ok(()) => {
								println!(
									"node checkout reset: {}",
									Repo.display()
								);
							},

							Err(Error) => {
								return Err(format!(
									"Node reset refused: {}",
									Error
								));
							},
						}
					}

					Ok(())
				},

				Err(Error) => Err(format!("Node refused: {}", Error)),
			}
		},

		Some(Enum::Harness { Editor, WaterDir, Port }) => {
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

					let ServerRoot =
						Hosted::JSON::Field::Str::Fn(&Value, "serverRoot")
							.unwrap_or("");

					let Path = WaterDir.join("Harness").join("Events.json");

					match Hosted::JSON::Write::Fn(&Path, &Value) {
						Ok(()) => {
							println!(
								"{}",
								serde_json::json!({
									"events": Count,
									"eventsPath": Path.to_string_lossy(),
									"port": Port,
									"serverRoot": ServerRoot,
									"targets": Target,
								})
							);

							Ok(())
						},

						Err(Error) => {
							Err(format!(
								"Harness refused: Events_Write_Failed: {}",
								Error
							))
						},
					}
				},

				Err(Error) => Err(format!("Harness refused: {}", Error)),
			}
		},

		Some(Enum::NodeBuild { Repo, Patch, Prefix }) => {
			match tokio::task::spawn_blocking(move || {
				Node::Build::Fn::Fn(&Repo, &Patch, &Prefix)
			})
			.await
			{
				Ok(Ok(Binary)) => {
					println!("node built: {}", Binary.display());

					Ok(())
				},

				Ok(Err(Error)) => Err(format!("Node build refused: {}", Error)),

				Err(Error) => {
					Err(format!("Node build refused: Task_Failed: {}", Error))
				},
			}
		},

		Some(Enum::Policy { Editor, Out }) => {
			match Policy::Surface::Policy::Fn(&Editor, &Out) {
				Ok(Value) => {
					let Counts =
						Value.get("counts").cloned().unwrap_or_default();

					let Effects =
						Counts.get("effects").cloned().unwrap_or_default();

					let Strategies =
						Counts.get("strategies").cloned().unwrap_or_default();

					println!(
						"policy {} surface(s) effects={} strategies={} -> \
						 {}/Policy.json",
						Counts
							.get("total")
							.and_then(|Item| Item.as_u64())
							.unwrap_or(0),
						Effects,
						Strategies,
						Out.display()
					);

					Ok(())
				},

				Err(Error) => Err(format!("Policy refused: {}", Error)),
			}
		},

		Some(Enum::Oracle { Editor, WaterDir }) => {
			match Parity::Parity::Oracle::Fn::Fn(&Editor, &WaterDir) {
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
						"oracle scenarios={} suites={} tests={} files={} \
						 corroboration={} diagnostics={} executed={} files/{} suites/{} \
						 tests ({} passed, {} failed, {} skipped) -> {}/Oracle.json",
						Field("scenarios"),
						Field("suites"),
						Field("tests"),
						Field("files"),
						Field("corroboration"),
						Field("diagnostics"),
						Field("executedFiles"),
						Field("executedSuites"),
						Field("executedTests"),
						Field("executedPassed"),
						Field("executedFailed"),
						Field("executedSkipped"),
						WaterDir.display()
					);

					Ok(())
				},

				Err(Error) => Err(format!("Oracle refused: {}", Error)),
			}
		},

		None => Ok(()),
	}
}

use std::path::Path;

use crate::CLI::Verb::Enum;
