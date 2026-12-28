//! # Parity::Parity::Differential::Sample::Next: Next
//!
//! ## Contract
//!
//! - Leaf `Next` of `Parity::Parity::Differential::Sample`; the parent router
//!   contract applies.

/// Deterministic xorshift64* step.
pub(super) fn Fn(State:&mut u64) -> u64 {

	let mut X = *State;

	X ^= X >> 12;

	X ^= X << 25;

	X ^= X >> 27;

	*State = X;

	X.wrapping_mul(0x2545F4914F6CDD1D)
}
