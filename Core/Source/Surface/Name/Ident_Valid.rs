//! # Core::Surface::Name::Ident_Valid: Rust identifier check
//!
//! ## Contract
//!
//! - `Fn(Name) -> bool`: whether `Name` can be passed to
//!   `proc_macro2::Ident::new` without a panic: an ASCII alphabetic or `_`
//!   first char followed by ASCII alphanumerics or `_`.
//!
//! ## Limits
//!
//! - ASCII only; non-ASCII identifiers are refused.

/// Whether `Name` can be passed to `proc_macro2::Ident::new` without a panic.
pub fn Fn(Name:&str) -> bool {

	let mut Chars = Name.chars();

	match Chars.next() {
		Some(First) => {
			(First.is_ascii_alphabetic() || First == '_')

				&& Chars.all(|Each| Each.is_ascii_alphanumeric() || Each == '_')
		},

		None => false,
	}
}
