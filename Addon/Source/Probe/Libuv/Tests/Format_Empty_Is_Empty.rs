//! # Addon::Probe::Libuv::Tests::Format_Empty_Is_Empty: an empty list formats as the empty string

/// An empty list formats as the empty string.
#[test]
fn Fn() {

	assert_eq!(super::super::Format::Fn(&[]), "");
}
