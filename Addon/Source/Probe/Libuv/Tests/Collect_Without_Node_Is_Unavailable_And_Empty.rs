//! # Addon::Probe::Libuv::Tests::Collect_Without_Node_Is_Unavailable_And_Empty: collecting outside a Node host degrades to an unavailable snapshot

/// Collecting outside a Node host degrades to an unavailable snapshot.
#[test]
fn Fn() {

	let Current = super::super::Collect::Fn();

	assert!(!Current.Available);

	assert!(Current.Handles.is_empty());

	assert_eq!(Current.Now, 0);
}
