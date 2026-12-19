//! # ExampleRecord::Run: one call, one Tile
//!
//! ## What this is
//!
//! Builds a Fabric with one Surface port, records one `Event` for it, runs
//! `Water::Splash::Run` and returns the `Report` (including `Produced`: the
//! `Tile::Struct` rows).
//!
//! ## What it refuses
//!
//! - A refused Water pass: propagated as `Err`.

/// Runs the recording example into `Root`.
pub fn Fn(Root:&std::path::Path) -> Result<Water::Report::Struct, String> {
	let Call = crate::Call::Struct { Value:"hello".into() };

	let Port = "Example/Record/call";

	Water::Splash::Run::Fn(
		&Water::Fabric::Struct {
			Port:vec![Water::Port::Struct {
				ID:Port.into(),

				Role:Water::Role::Enum::Surface,

				Transports:vec!["InProcess".into()],

				Techs:vec!["Rust".into()],

				In:vec!["Value".into()],

				Out:vec!["Value".into()],
			}],
			Weave:Vec::new(),
			Wire:Vec::new(),
		},
		&Water::Repository::Struct::New(Root),
		&vec![Water::Event::Struct {
			Port:Port.into(),

			ArgsBytes:Call.Value.len(),

			ResultBytes:Call.Value.len(),

			DurationMS:0,

			Error:false,

			Flow:"record".into(),

			Stack:Vec::new(),
		}],
	)
}
