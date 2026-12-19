use std::path::PathBuf;

fn main() {
	napi_build::setup();

	println!("cargo:rerun-if-changed=Probe.ts");

	println!("cargo:rerun-if-changed=Source/Library.rs");

	// cargo emits libAddon.dylib / libAddon.so / Addon.dll; link
	// `<profile>/probe.node` to it so `probe.node` exists after the build with
	// no copy step (Node requires the .node extension to load an addon).
	if let Ok(Out) = std::env::var("OUT_DIR") {
		let Out = PathBuf::from(Out);

		if let Some(Profile) = Out.ancestors().find(|Item| {
			Item.join("build").is_dir()
				&& Item.file_name().map(|Name| Name != "build").unwrap_or(false)
		}) {
			let Target = if cfg!(target_os = "macos") {
				"libAddon.dylib"
			} else if cfg!(target_os = "windows") {
				"Addon.dll"
			} else {
				"libAddon.so"
			};

			let Link = Profile.join("probe.node");

			let _ = std::fs::remove_file(&Link);

			#[cfg(unix)]
			{
				let _ = std::os::unix::fs::symlink(Target, &Link);
			}

			#[cfg(windows)]
			{
				let _ = std::fs::copy(Profile.join(Target), &Link);
			}
		}
	}
}
