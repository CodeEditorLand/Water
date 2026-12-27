//! # LibraryExtension::Synthetic::Codegen::Validate: Validate
//!
//! ## Contract
//!
//! - Leaf `Validate` of `LibraryExtension::Synthetic::Codegen`; the parent
//!   router contract applies.

/// Parses the assembled synthetic section through the shared OXC parse
/// boundary as CommonJS and refuses diagnostics.
///
/// # Errors
///
/// Returns the joined OXC parse diagnostics.
pub(in crate::Synthetic) fn Fn(Text:&str) -> Result<(), String> {
	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		Text,
		SourceType::cjs(),
	);

	let Messages = Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed);

	if Messages.is_empty() {
		return Ok(());
	}

	Err(format!(
		"generated synthetic section does not parse: {}",
		Messages.join("; ")
	))
}

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::SourceType;
