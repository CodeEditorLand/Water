//! Probe test: real Editor classification.
use std::path::PathBuf;

fn Editor() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../..")
		.join("Dependency/Microsoft/Dependency/Editor")
}

#[test]
fn Probe() {
	let Out = std::env::temp_dir().join("waterpolicy-probe-out");
	let _ = std::fs::remove_dir_all(&Out);
	let Value = WaterPolicy::Policy::Fn(&Editor(), &Out).expect("policy");
	let Surfaces = Value["surfaces"].as_array().unwrap();
	println!("COUNT {}", Surfaces.len());
	println!("COUNTS {}", Value["counts"]);
	for Row in Surfaces {
		println!(
			"ROW {} | {} | {} | skip={} | ch={} | reason={}",
			Row["Surface"].as_str().unwrap_or(""),
			Row["Effect"],
			Row["Strategy"],
			Row["Skip"],
			Row["Channel"].as_str().unwrap_or(""),
			Row["Reason"].as_str().unwrap_or("")
		);
	}
}
