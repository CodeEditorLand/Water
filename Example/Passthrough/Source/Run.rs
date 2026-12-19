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

	let Ports = vec![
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
	];

	let Fabric =
		Water::Fabric::Struct { Ports, Wires:Vec::new(), Weaves:Vec::new() };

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
		Port:SelfPort.into(),
		ArgsBytes:Value.len(),
		ResultBytes:Passed.len(),
		DurationMS:0,
		Error:false,
		Flow:"self".into(),
		Stack:Vec::new(),
	});

	let Repository = Water::Repository::Struct::New(Root);

	let Report = Water::Splash::Run::Fn(&Fabric, &Repository, &Events)?;

	Ok((
		crate::Call::Struct { Port:Port.into(), Value, Passed, Mocked },
		Report,
	))
}
