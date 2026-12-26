//! # LibraryExampleRecord::Run: one call, one Tile
//!
//! ## Contract
//!
//! - `Fn(Root:&std::path::Path) -> Result<Water::Report::Struct, String>`:
//!   declares a Fabric with one `Surface` port (`Example/Record/call`), records
//!   one event for it (`Flow: "record"`, `Error: false`, zero duration,
//!   `ArgsBytes` and `ResultBytes` from `Call::Struct::Value`), and runs
//!   `Water::Splash::Run::Fn`.
//! - Refuses a refused Water pass by propagating its error (mechanism:
//!   `Result`/`?`).
//!
//! ## Limits
//!
//! - Tile `Provider` and state come from the promoter rules under `Root`; the
//!   default `Example/*` rule classifies the port as `passthrough`.
//! - The fabric declares no `Weave` or `Wire` entries and records one event
//!   only.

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

		&Water::Repository::Handle::Struct::New(Root),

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
