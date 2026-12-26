//! # Reverse::Reverse::Emit::Surface_Source: Surface Source
//!
//! ## Contract
//!
//! - Leaf `Surface_Source` of `Reverse::Reverse::Emit`; the parent router
//!   contract applies.

/// One surface stub: `SURFACE`/`STATUS` consts, a trait named by the exact
/// surface name, and its impl for the shared `Surface` marker.
pub(in crate::Reverse) fn Fn(
	Surface:&str,

	Status:&str,
) -> Result<String, String> {

	let Trait = Hosted::Code::Ident::Fn(Surface);

	Render::Fn(
		quote! {
			/// Exact schema surface name.
			pub const SURFACE:&str = #Surface;

			/// Reverse status (`observed`, `emitted` or `declared_only`).
			pub const STATUS:&str = #Status;

			/// Mountain-side stub trait keyed by the exact surface name.
			#[allow(non_camel_case_types)]
			pub trait #Trait {
				/// Exact schema surface name.
				fn Surface(&self) -> &'static str {
					SURFACE
				}
			}

			impl #Trait for super::Surface {}
		},

		&format!("//! # {Surface}"),
	)
}

use quote::quote;

use super::Render;
