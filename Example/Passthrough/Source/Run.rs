//! # LibraryExamplePassthrough::Run: real upstream, mock upstream, self-observation
//!
//! ## Contract
//!
//! - `Fn(Root:&std::path::Path) -> Result<(crate::Call::Struct,
//!   Water::Report::Struct), String>`: declares two `Surface` ports
//!   (`Example/Passthrough/call`, `Example/Passthrough/self`), records one
//!   `Pass` call with a real upstream (`to_uppercase`) and one with a mock
//!   upstream, pushes a self-observation event for the self port, then runs
//!   `Water::Splash::Run::Fn` and returns the call and the report.
//! - `MUST` record both upstream calls against the same port (mechanism: one
//!   `Port` string passed to both `Pass` calls).
//! - Refuses a refused Water pass by propagating its error (mechanism:
//!   `Result`/`?`).
//!
//! ## Limits
//!
//! - Tile `Provider` and state come from the promoter rules under `Root`: the
//!   default `Example/*` rule classifies the ports as `passthrough`, so the
//!   produced tiles are `Provider: "Passthrough"` and `Active`, but a
//!   `Promoter.json` there can change that.
//! - The mock upstream returns the fixed string `"mock"`; the self event's
//!   `ResultBytes` is the real upstream result length and its `DurationMS` is
//!   `0`.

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

			&Water::Repository::Handle::Struct::New(Root),

			&Events,
		)?,
	))
}
