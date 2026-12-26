//! # LibraryWater::Example: a miniature VS Code-like fabric and one loop pass
//!
//! ## Contract
//!
//! - `Fn(Root:&std::path::Path) -> Result<crate::Report::Struct, String>`:
//!   builds a fixed five-port Fabric, validates weave `R3`, requires a
//!   non-empty strand from `VSCodeAPI/workspace/openTextDocument` to
//!   `Capability/OS.fs`, checks one legal and one refused seep, and runs one
//!   `Splash::Run::Fn` pass into `Root` with five events.
//! - Refuses an illegal weave or failed loop pass by propagating the `Err`
//!   (mechanism: `Result` and `?`).
//! - Refuses an empty strand with `Err("No_Strand")` (mechanism: `Result`).
//! - Refuses a surface→capability seep that succeeds when it must fail with
//!   `Err("Capability_Needs_Host not enforced")` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Exercises only the hard-coded demo topology and five events; it does not
//!   validate arbitrary fabrics.
//! - Does not clean or prepare `Root`; `Splash::Run::Fn` owns repository
//!   effects.

/// Runs the full demo into `Root`.
pub fn Fn(Root:&std::path::Path) -> Result<crate::Report::Struct, String> {

	let Port = vec![
		crate::Port::Struct {
			ID:"VSCodeAPI/workspace/openTextDocument".into(),

			Role:crate::Role::Enum::Surface,

			Transports:vec!["RPCProtocol".into(), "ShellIPC".into()],

			Techs:vec!["JS".into(), "Node".into()],

			In:vec!["Uri".into()],

			Out:vec!["TextDocument".into()],
		},

		crate::Port::Struct {
			ID:"Boundary/RPCProtocol".into(),

			Role:crate::Role::Enum::Boundary,

			Transports:vec!["RPCProtocol".into()],

			Techs:vec!["Node".into()],

			In:vec![],

			Out:vec![],
		},

		crate::Port::Struct {
			ID:"ExtHost/MainThreadWorkspace/$openTextDocument".into(),

			Role:crate::Role::Enum::Surface,

			Transports:vec!["RPCProtocol".into(), "InProcess".into()],

			Techs:vec!["Node".into()],

			In:vec!["Uri".into()],

			Out:vec!["TextDocument".into()],
		},

		crate::Port::Struct {
			ID:"Node/fs/readFileSync".into(),

			Role:crate::Role::Enum::Surface,

			Transports:vec!["InProcess".into()],

			Techs:vec!["Node".into(), "Rust".into()],

			In:vec!["Path".into()],

			Out:vec!["Buffer".into()],
		},

		crate::Port::Struct {
			ID:"Capability/OS.fs".into(),

			Role:crate::Role::Enum::Capability,

			Transports:vec!["InProcess".into()],

			Techs:vec!["OS".into()],

			In:vec!["Path".into()],

			Out:vec!["Buffer".into()],
		},
	];

	let Wire = vec![
		crate::Wire::Struct {
			From:"VSCodeAPI/workspace/openTextDocument".into(),

			To:"Boundary/RPCProtocol".into(),

			Transports:vec!["RPCProtocol".into()],

			Atoms:vec!["Uri".into()],

			Cost:1,
		},

		crate::Wire::Struct {
			From:"Boundary/RPCProtocol".into(),

			To:"ExtHost/MainThreadWorkspace/$openTextDocument".into(),

			Transports:vec!["RPCProtocol".into()],

			Atoms:vec!["Uri".into()],

			Cost:1,
		},

		crate::Wire::Struct {
			From:"ExtHost/MainThreadWorkspace/$openTextDocument".into(),

			To:"Node/fs/readFileSync".into(),

			Transports:vec!["InProcess".into()],

			Atoms:vec!["Path".into()],

			Cost:1,
		},

		crate::Wire::Struct {
			From:"Node/fs/readFileSync".into(),

			To:"Capability/OS.fs".into(),

			Transports:vec!["InProcess".into()],

			Atoms:vec!["Path".into()],

			Cost:1,
		},
	];

	let mut Selection = bbtree::unsync::BBTreeMap::new();

	Selection.insert(
		"VSCodeAPI/workspace/openTextDocument".to_string(),

		"JS".to_string(),
	);

	Selection.insert("Boundary/RPCProtocol".to_string(), "Node".to_string());

	Selection.insert(
		"ExtHost/MainThreadWorkspace/$openTextDocument".to_string(),

		"Node".to_string(),
	);

	Selection.insert("Node/fs/readFileSync".to_string(), "Rust".to_string());

	Selection.insert("Capability/OS.fs".to_string(), "OS".to_string());

	let mut Fabric = crate::Fabric::Struct { Port, Weave:Vec::new(), Wire };

	Fabric.Weave.push(crate::Fabric::Enumerate::Fn(&Fabric, "R3", &Selection)?);

	if crate::Fabric::Strand::Fn(
		&Fabric,

		"VSCodeAPI/workspace/openTextDocument",

		"Capability/OS.fs",

		8,
	)
	.is_empty()

	{
		return Err("No_Strand".into());
	}

	let Seep = crate::Seep::Check::Fn(
		&Fabric,

		"VSCodeAPI/workspace/openTextDocument",

		"Boundary/RPCProtocol",

		"RPCProtocol",

		&["Encode", "Trace", "Tee"],

		"flow-1",

		0,
	)?;

	if crate::Seep::Check::Fn(
		&Fabric,

		"VSCodeAPI/workspace/openTextDocument",

		"Capability/OS.fs",

		"InProcess",

		&["Pass"],

		"flow-2",

		0,
	)
	.is_ok()

	{
		return Err("Capability_Needs_Host not enforced".into());
	}

	let _ = Seep;

	Ok(crate::Splash::Run::Fn(
		&Fabric,

		&crate::Repository::Handle::Struct::New(Root),

		&vec![
			crate::Event::Struct {
				Port:"VSCodeAPI/workspace/openTextDocument".into(),

				ArgsBytes:80,

				ResultBytes:4096,

				DurationMS:4,

				Error:false,

				Flow:"flow-1".into(),

				Stack:vec![],
			},

			crate::Event::Struct {
				Port:"VSCodeAPI/workspace/openTextDocument".into(),

				ArgsBytes:80,

				ResultBytes:2048,

				DurationMS:9,

				Error:false,

				Flow:"flow-1".into(),

				Stack:vec![],
			},

			crate::Event::Struct {
				Port:"Node/fs/readFileSync".into(),

				ArgsBytes:32,

				ResultBytes:1024,

				DurationMS:1,

				Error:false,

				Flow:"flow-1".into(),

				Stack:vec![],
			},

			crate::Event::Struct {
				Port:"ExtHost/MainThreadWorkspace/$openTextDocument".into(),

				ArgsBytes:80,

				ResultBytes:4096,

				DurationMS:6,

				Error:false,

				Flow:"flow-1".into(),

				Stack:vec![],
			},

			crate::Event::Struct {
				Port:"VSCodeAPI/workspace/openTextDocument".into(),

				ArgsBytes:64,

				ResultBytes:512,

				DurationMS:2,

				Error:false,

				Flow:"flow-1".into(),

				Stack:vec![
					"VSCodeAPI/workspace/openTextDocument".into(),
					"Node/fs/readFileSync".into(),
				],
			},
		],
	)?)
}
