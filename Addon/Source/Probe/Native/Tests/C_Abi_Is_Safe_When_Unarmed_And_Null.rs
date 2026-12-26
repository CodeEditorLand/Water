//! # Addon::Probe::Native::Tests::C_Abi_Is_Safe_When_Unarmed_And_Null: the C-ABI entry accepts null pointers and an unarmed flag without panicking

/// The C-ABI entry accepts null pointers and an unarmed flag without
/// panicking.
#[test]
fn Fn() {

	Events::Ring::Armed::Set::Fn(false);

	super::super::WaterNativeRecord::Fn(
		std::ptr::null(),

		std::ptr::null(),

		std::ptr::null(),

		false,
	);
}
