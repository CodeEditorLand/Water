//! # Addon::Probe::Libuv::Tests::Snapshot_When_Unarmed_Returns_Count: recording a snapshot while unarmed is a no-op that returns the count

/// Recording a snapshot while unarmed is a no-op that returns the count.
#[test]
fn Fn() {

	Events::Ring::Armed::Set::Fn(false);

	assert_eq!(super::super::Snapshot_Fn::Fn().expect("snapshot"), 0);
}
