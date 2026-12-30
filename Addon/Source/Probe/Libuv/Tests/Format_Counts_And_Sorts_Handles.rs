//! # Addon::Probe::Libuv::Tests::Format_Counts_And_Sorts_Handles: formatting sorts names and counts duplicates

/// Formatting sorts names and counts duplicates.
#[test]
fn Fn() {

	assert_eq!(
		super::super::Format::Fn(&vec![
			"pipe".to_string(),

			"tcp".to_string(),

			"pipe".to_string()
		]),

		"pipe=2,tcp=1"
	);
}
