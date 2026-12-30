//! # Schema::Test::Fixture::Support::NOTEBOOK_SIGNATURE: NOTEBOOK_SIGNATURE

//! ## Contract
//!
//! - Leaf `Support::NOTEBOOK_SIGNATURE` of `Schema::Test::Fixture`; the parent
//!   router contract applies.

/// Exact `setNotebookTypeResolver` signature expected in the fixture.
pub const Const:&str = concat!(
	"setNotebookTypeResolver(resolver: ",

	"NotebookInfoResolver | undefined): void"
);
