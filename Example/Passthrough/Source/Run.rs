//! # ExamplePassthrough::Run: real upstream, mock upstream, self-observation
//!
//! ## What this is
//!
//! Calls `Pass` with a real upstream (`to_uppercase`) and with a mock upstream,
//! records a self-observation call on `Example/Passthrough/self`, then runs
//! `Water::Splash::Run`; returns the `Report` with the produced `Tile::Struct`
//! rows (`Provider: "Passthrough"`, `Active`).
//!
//! ## What it refuses
//!
//! - A refused Water pass: propagated as `Err`.

/// Runs the passthrough example into `Root`.
pub fn Fn(
	Root:&std::path::Path,
) -> Result<(crate::Call::Struct, Water::Report::Struct), String> {
	let Port = "Example/Passthrough/call";

	let SelfPort = "Example/Passthrough/self";

	let Value = "hello".to_string();

	let Fabric = Water::Fabric::Struct {
		Port:vec![
			Water::Port::Struct {
				ID:Port.into(),

				Role:Water::Role::Enum::Surface,

				Transports:vec!["InProcess".into()],

				Techs:vec!["Rust".into()],

				In:vec!["Value".into()],

				Out:vec!["Value".into()],
			},
			Water::Port::Struct {
				ID:SelfPort.into(),

				Role:Water::Role::Enum::Surface,

				Transports:vec!["InProcess".into()],

				Techs:vec!["Rust".into()],

				In:vec![],

				Out:vec![],
			},
		],

		Weave:Vec::new(),

		Wire:Vec::new(),
	};

	let mut Events:Vec<Water::Event::Struct> = Vec::new();

	let Passed = crate::Pass::Fn(
		Port,
		&Value,
		&|Item| Item.to_uppercase(),
		&mut Events,
		"real",
	);

	let Mocked = crate::Pass::Fn(
		Port,
		&Value,
		&|_| "mock".to_string(),
		&mut Events,
		"mock",
	);

	Events.push(Water::Event::Struct {
		ArgsBytes:Value.len(),
		DurationMS:0,
		Error:false,
		Flow:"self".into(),
		Port:SelfPort.into(),
		ResultBytes:Passed.len(),
		Stack:Vec::new(),
	});

	Ok((
		crate::Call::Struct { Mocked, Passed, Port:Port.into(), Value },
		Water::Splash::Run::Fn(
			&Fabric,
			&Water::Repository::Struct::New(Root),
			&Events,
		)?,
	))
}
