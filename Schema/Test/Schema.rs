//! # WaterSchema::Test::Schema: placeholder parser contract
//!
//! ## What this is
//!
//! Confirms the stub compiles and reports `Not_Implemented` until the VS Code
//! TypeScript schema parser lands.

use WaterSchema::Schema;

#[test]
fn Stub_Refuses() {
	let Root = std::path::Path::new(".");

	assert_eq!(
		Schema::Fn(&Root.join("languageFeatures.ts"), &Root.join("extHost.api.impl.ts"), Root),
		Err("Not_Implemented".to_string())
	);
}
