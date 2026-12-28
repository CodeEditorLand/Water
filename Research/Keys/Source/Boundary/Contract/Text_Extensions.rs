//! # ResearchKeys::Boundary::Contract::Text_Extensions: Text Extensions
//!
//! ## Contract
//!
//! - Leaf `Text_Extensions` of `ResearchKeys::Boundary::Contract`; the parent
//!   router contract applies.

/// Text extensions scanned under product source and generated/override trees.
pub(in crate::Boundary) const Const:&[&str] = &[
	"rs", "ts", "tsx", "js", "jsx", "mjs", "cjs", "json", "toml", "astro",

	"proto", "sh", "md",
];
