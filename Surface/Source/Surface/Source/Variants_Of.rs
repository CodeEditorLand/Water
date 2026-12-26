//! # Surface::Surface::Source::Variants_Of: parse ProviderType variant names
//!
//! ## Contract
//!
//! - `Fn(Text) -> Vec<String>`: the `ProviderType::Enum` variant names with
//!   explicit discriminants, parsed from Rust source with `syn`.
//!
//! ## Limits
//!
//! - Returns an empty list when the source does not parse or has no top-level
//!   `Enum` item.

/// The `ProviderType::Enum` variant names with explicit discriminants, parsed
/// from Rust source with `syn`.
///
/// Returns an empty list when the source does not parse or has no top-level
/// `Enum` item.
pub(super) fn Fn(Text:&str) -> Vec<String> {

	let Ok(File) = syn::parse_file(Text) else {
		return Vec::new();
	};

	let mut Out:Vec<String> = Vec::new();

	for Item in File.items {
		let syn::Item::Enum(Item) = Item else {
			continue;
		};

		if Item.ident != "Enum" {
			continue;
		}

		for Variant in Item.variants {
			if Variant.discriminant.is_some() {
				Out.push(Variant.ident.to_string());
			}
		}
	}

	Out
}
