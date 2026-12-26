//! # CLI::Run::Drain: the `Drain` verb
//!
//! ## Contract
//!
//! - `Fn(Target: &[String], Root: &Path) -> Result<(), String>`: drains the
//!   in-memory events from every inspector target, folds them into
//!   `Event::Struct` and `Port::Struct` rows, runs `Splash::Run::Fn` over the
//!   repository at `Root`, and prints the report and digest.
//! - Refuses a drain error, a bad JSON payload and a Splash error (mechanism:
//!   `anyhow::Result`).
//!
//! ## Limits
//!
//! - A payload entry without a `Port` is skipped; a non-array payload is
//!   skipped with no message.

/// Run `Drain`: drain the events from the targets and run Splash.
pub async fn Fn(Target:&[String], Root:&Path) -> Result<(), String> {

	let Pairs = match Shock::Shock::MultiDrain::Fn(Target).await {
		Ok(Items) => Items,

		Err(Error) => {
			return Err(format!("Drain refused: {}", Error));
		},
	};

	let mut Events:Vec<crate::Event::Struct> = Vec::new();

	let mut PortRow:Vec<crate::Port::Struct> = Vec::new();

	for (Target, JSONText) in Pairs.iter() {
		let Ok(List) = Hosted::JSON::Parse::Fn(JSONText) else {
			return Err(format!("Drain refused: bad JSON from {}", Target));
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

			Events.push(crate::Event::Struct {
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
				PortRow.push(crate::Port::Struct {
					ID:Port.into(),
					Role:crate::Role::Enum::Surface,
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

	let Fabric = crate::Fabric::Struct {
		Port:PortRow,

		Wire:Vec::new(),

		Weave:Vec::new(),
	};

	let Repository = crate::Repository::Handle::Struct::New(Root);

	match crate::Splash::Run::Fn(&Fabric, &Repository, &Events) {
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

			Ok(())
		},

		Err(Error) => Err(format!("Splash refused: {}", Error)),
	}
}

use std::path::Path;
