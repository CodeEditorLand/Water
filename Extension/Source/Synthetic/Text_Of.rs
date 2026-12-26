//! # LibraryExtension::Synthetic::Text_Of: build the generated synthetic section
//!
//! ## Contract
//!
//! - Leaf `Text_Of` of `LibraryExtension::Synthetic`; the parent router
//!   contract applies.

/// Builds the generated synthetic section of `extension.js`: the generated
/// prose comments, the compiled helper/provider/runner/wrapper fragments and
/// the schema-derived call sites, maps and command registration rendered as
/// OXC AST through `Codegen::Middle::Fn`.
///
/// # Errors
///
/// Returns `Schema_Has_No_Languages_Methods`, an incomplete schema parameter
/// from `Parse::Params`, or the OXC parse diagnostics of the assembled section.
pub fn Fn(Model:&Model) -> Result<String, String> {

	let Methods = Package::Languages_Methods::Fn(Model);

	if Methods.is_empty() {
		return Err("Schema_Has_No_Languages_Methods".to_string());
	}

	let Middle = Codegen::Middle::Fn(Model, &Methods)?;

	let mut Out = String::new();

	Out.push_str("// ");

	Out.push_str(
		Hosted::Markdown::Block::FenceBody::Fn(Fragment::Generated_Note::Const)
			.trim(),
	);

	Out.push('\n');

	Out.push_str("// ");

	Out.push_str(
		Hosted::Markdown::Block::FenceBody::Fn(Fragment::CallSites_Note::Const)
			.trim(),
	);

	Out.push_str("\n\n");

	Out.push_str(Fragment::Helpers_Text::Const);

	Out.push_str(Fragment::Provider_Text::Const);

	Out.push_str(&Middle);

	if !Middle.ends_with('\n') {
		Out.push('\n');
	}

	Out.push_str(Fragment::Run_Text::Const);

	Out.push_str(Fragment::Wrapper_Text::Const);

	Codegen::Validate::Fn(&Out)?;

	Ok(Out)
}

use Schema::Schema::Shape::Model::Struct as Model;

use super::{Codegen, Fragment, Package};
