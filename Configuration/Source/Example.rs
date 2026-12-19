//! # Water::Example: a miniature VS Code-like fabric and one loop pass
//!
//! ## What this is
//!
//! Builds a tiny Fabric with a surface
//! (`VSCodeApi/workspace/openTextDocument`), a boundary
//! (`Boundary/RPCProtocol`), a second surface (`ExtHost/MainThreadWorkspace/
//! $openTextDocument`), a Node surface (`Node/fs/readFileSync`) and a
//! capability (`Capability/OS.fs`), validates weave `R3`, enumerates strands,
//! checks a legal seep and a refused seep, folds events into profiles and runs
//! one Splash pass into the repository - including one re-entrant call
//! (`openTextDocument` on its own stack) that clones its tile (`<base>@1`,
//! `Parent`, `Depth`, `Flow`).
//!
//! ## What it refuses
//!
//! - An illegal weave, an empty strand, a legal surface→capability hop, or a
//!   failed loop pass: returned as `Err`.

/// Runs the full demo into `Root`.
pub fn Fn(Root:&std::path::Path) -> Result<crate::Report::Struct, String> {
	let Ports = vec![
		crate::Port::Struct {
			ID:"VSCodeApi/workspace/openTextDocument".into(),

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

	let Wires = vec![
		crate::Wire::Struct {
			From:"VSCodeApi/workspace/openTextDocument".into(),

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

	let mut Selection = std::collections::BTreeMap::new();

	Selection.insert(
		"VSCodeApi/workspace/openTextDocument".to_string(),
		"JS".to_string(),
	);

	Selection.insert("Boundary/RPCProtocol".to_string(), "Node".to_string());

	Selection.insert(
		"ExtHost/MainThreadWorkspace/$openTextDocument".to_string(),
		"Node".to_string(),
	);

	Selection.insert("Node/fs/readFileSync".to_string(), "Rust".to_string());

	Selection.insert("Capability/OS.fs".to_string(), "OS".to_string());

	let mut Fabric = crate::Fabric::Struct { Ports, Wires, Weaves:Vec::new() };

	let Weave = crate::Fabric::Enumerate::Fn(&Fabric, "R3", &Selection)?;

	Fabric.Weaves.push(Weave);

	let Strands = crate::Fabric::Strand::Fn(
		&Fabric,
		"VSCodeApi/workspace/openTextDocument",
		"Capability/OS.fs",
		8,
	);

	if Strands.is_empty() {
		return Err("No_Strand".into());
	}

	let Seep = crate::Seep::Check::Fn(
		&Fabric,
		"VSCodeApi/workspace/openTextDocument",
		"Boundary/RPCProtocol",
		"RPCProtocol",
		&["Encode", "Trace", "Tee"],
		"flow-1",
		0,
	)?;

	if crate::Seep::Check::Fn(
		&Fabric,
		"VSCodeApi/workspace/openTextDocument",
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

	let Events = vec![
		crate::Event::Struct {
			Port:"VSCodeApi/workspace/openTextDocument".into(),

			ArgsBytes:80,

			ResultBytes:4096,

			DurationMS:4,

			Error:false,

			Flow:"flow-1".into(),

			Stack:vec![],
		},
		crate::Event::Struct {
			Port:"VSCodeApi/workspace/openTextDocument".into(),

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
			Port:"VSCodeApi/workspace/openTextDocument".into(),

			ArgsBytes:64,

			ResultBytes:512,

			DurationMS:2,

			Error:false,

			Flow:"flow-1".into(),

			Stack:vec![
				"VSCodeApi/workspace/openTextDocument".into(),
				"Node/fs/readFileSync".into(),
			],
		},
	];

	let Repository = crate::Repository::Struct::New(Root);

	let Report = crate::Splash::Run::Fn(&Fabric, &Repository, &Events)?;

	Ok(Report)
}
