use std::path::PathBuf;
use std::process::Command;

fn main() {
	if cfg!(target_os = "macos") {
		println!("cargo:rustc-cdylib-link-arg=-undefined");
		println!("cargo:rustc-cdylib-link-arg=dynamic_lookup");
	}

	let Manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
	let Out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
	let ProbeDir = Manifest.join("Addon");
	let OutDir = Out.join("ProbeOut");

	println!("cargo:rerun-if-changed=Addon/Probe.ts");
	println!("cargo:rerun-if-changed=build.rs");

	let Workspace = Manifest.parent().and_then(|Item| Item.parent()).map(|Item| Item.to_path_buf()).unwrap_or_else(|| Manifest.clone());
	let Candidates = [
		std::env::var("REST_BIN").ok().map(PathBuf::from),
		Some(Workspace.join("Target/debug/Rest")),
		Some(Workspace.join("Target/release/Rest")),
	];

	let Rest = Candidates
		.into_iter()
		.flatten()
		.find(|Item| Item.exists())
		.unwrap_or_else(|| panic!("Rest binary not found; build it with `cargo build -p Rest` or set REST_BIN"));

	let _ = std::fs::create_dir_all(&OutDir);

	let Status = Command::new(&Rest)
		.arg("compile")
		.arg("--input")
		.arg(&ProbeDir)
		.arg("--output")
		.arg(&OutDir)
		.arg("--module")
		.arg("commonjs")
		.status()
		.unwrap_or_else(|Error| panic!("failed to run Rest ({}): {}", Rest.display(), Error));

	assert!(Status.success(), "Rest compile failed for Addon/Probe.ts");

	let Compiled = OutDir.join("Probe.js");
	let Text = std::fs::read_to_string(&Compiled).unwrap_or_else(|Error| panic!("Rest did not emit {}: {}", Compiled.display(), Error));

	std::fs::write(Out.join("Bootstrap.js"), Text).expect("write Bootstrap.js");
}
