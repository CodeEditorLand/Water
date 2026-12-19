//! # WaterSchema::Fixture: procedural TypeScript fixture generator
//!
//! ## What this is
//!
//! Emits minimal, parseable TypeScript fixtures from a parsed `Model`:
//!
//! - `languageFeatures.ts`: `type LanguageFeatureRegistry<T> = unknown;`, one
//!   provider type alias per field type argument, and every `Model.Interfaces`
//!   declaration with its `readonly` fields and method signatures.
//! - `extHost.api.impl.ts`: the `vscode` / `extHostLanguageFeatures` /
//!   `extension` / `checkSelector` declarations plus the `languages` object
//!   with every `Model.Methods` signature and its `Targets` calls.
//!
//! Variants are produced by filtering the `Model` (`Without_Field`) before
//! generation; no hand-edited fixture is needed.
//!
//! ## What it refuses
//!
//! - A model with no interface: returned as `Err`.
//! - A field type that is not `LanguageFeatureRegistry<T>` with a type
//!   argument: returned as `Err` naming the field.
//! - Generated TypeScript that does not parse with Rest/OXC: returned as `Err`
//!   naming the file and diagnostics; nothing is written.

use std::path::Path;

use oxc_allocator::Allocator;
use oxc_ast::ast::{TSTypeName, TSTypeReference};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_span::GetSpan;

use crate::Schema::Model;

/// Generates both fixture files into `Out`.
///
/// Writes `languageFeatures.ts` and `extHost.api.impl.ts`. Returns the number
/// of emitted declarations (interface fields + interface methods + `languages`
/// methods), matching `Schema::Fn`.
pub fn Fn(Model:&Model, Out:&Path) -> Result<usize, String> {
	let Features = Language_Features(Model)?;

	let ExtHost = Ext_Host(Model)?;

	let Features_Path = Out.join("languageFeatures.ts");

	let ExtHost_Path = Out.join("extHost.api.impl.ts");

	crate::Schema::Check_Source(&Features, &Features_Path)?;

	crate::Schema::Check_Source(&ExtHost, &ExtHost_Path)?;

	crate::File::Ensure(Out)?;

	crate::File::Write(&Features_Path, &Features)?;

	crate::File::Write(&ExtHost_Path, &ExtHost)?;

	let Count = Model
		.Interfaces
		.iter()
		.map(|Interface| Interface.Fields.len() + Interface.Methods.len())
		.sum::<usize>()
		+ Model.Methods.len();

	Ok(Count)
}

/// Returns `(file name, text)` pairs for both generated fixtures without
/// writing them.
pub fn Texts(Model:&Model) -> Result<Vec<(&'static str, String)>, String> {
	let Features = Language_Features(Model)?;

	let ExtHost = Ext_Host(Model)?;

	Ok(vec![
		("languageFeatures.ts", Features),
		("extHost.api.impl.ts", ExtHost),
	])
}

/// Returns a copy of `Model` with every interface field named `Name` removed.
pub fn Without_Field(Model:&Model, Name:&str) -> Model {
	let mut Filtered = Model.clone();

	for Interface in &mut Filtered.Interfaces {
		Interface.Fields.retain(|Field| Field.Name != Name);
	}

	Filtered
}

/// Builds the `languageFeatures.ts` fixture text from `Model.Interfaces`.
pub fn Language_Features(Model:&Model) -> Result<String, String> {
	if Model.Interfaces.is_empty() {
		return Err("schema model has no interface".to_string());
	}

	let mut Out = String::new();

	Out.push_str("type LanguageFeatureRegistry<T> = unknown;\n");

	for Provider in Provider_Types(Model)? {
		Out.push_str(&format!("type {Provider} = unknown;\n"));
	}

	Out.push('\n');

	for (Index, Interface) in Model.Interfaces.iter().enumerate() {
		if Index > 0 {
			Out.push('\n');
		}

		Out.push_str(&format!("interface {} {{\n", Interface.Name));

		for Field in &Interface.Fields {
			let Prefix = if Field.Readonly { "readonly " } else { "" };

			Out.push_str(&format!(
				"\t{Prefix}{}: {};\n",
				Field.Name, Field.Type
			));
		}

		for Method in &Interface.Methods {
			Out.push_str(&format!("\t{};\n", Method.Signature));
		}

		Out.push_str("}\n");
	}

	Ok(Out)
}

/// Builds the `extHost.api.impl.ts` fixture text from `Model.Methods`.
pub fn Ext_Host(Model:&Model) -> Result<String, String> {
	let mut Out = String::new();

	Out.push_str("declare const vscode:any;\n");

	Out.push_str("declare const extHostLanguageFeatures:any;\n");

	Out.push_str("declare const extension:any;\n");

	Out.push_str("declare function checkSelector(selector: any):any;\n\n");

	Out.push_str("const languages: typeof vscode.languages = {\n");

	for Method in &Model.Methods {
		Out.push_str(&format!("\t{} {{\n", Method.Signature));

		match Method.Targets.as_slice() {
			[] => {
				Out.push_str("\t\treturn undefined;\n");
			},

			Targets => {
				for (Index, Target) in Targets.iter().enumerate() {
					if Index + 1 == Targets.len() {
						Out.push_str(&format!(
							"\t\treturn extHostLanguageFeatures.{Target}();\n"
						));
					} else {
						Out.push_str(&format!(
							"\t\textHostLanguageFeatures.{Target}();\n"
						));
					}
				}
			},
		}

		Out.push_str("\t},\n");
	}

	Out.push_str("};\n");

	Ok(Out)
}

/// Derives the unique provider type aliases from the field type arguments, in
/// field order.
fn Provider_Types(Model:&Model) -> Result<Vec<String>, String> {
	let mut Types:Vec<String> = Vec::new();

	for Interface in &Model.Interfaces {
		for Field in &Interface.Fields {
			let Some(Argument) = Type_Argument(&Field.Type)? else {
				return Err(format!(
					"field `{}` type `{}` is not LanguageFeatureRegistry<T>",
					Field.Name, Field.Type
				));
			};

			if Argument.is_empty() {
				return Err(format!(
					"field `{}` type `{}` has no provider type argument",
					Field.Name, Field.Type
				));
			}

			if !Types.iter().any(|Each| Each == &Argument) {
				Types.push(Argument);
			}
		}
	}

	Ok(Types)
}

/// Extracts `T` from `LanguageFeatureRegistry<T>` by parsing the type with
/// OXC and slicing the type argument AST span.
fn Type_Argument(Type:&str) -> Result<Option<String>, String> {
	let Text = format!("type _ = {Type};");

	let Allocator = Allocator::default();

	let Parsed =
		Parser::new(&Allocator, &Text, oxc_span::SourceType::ts()).parse();

	if let Some(Diagnostic) = Parsed.diagnostics.first() {
		return Err(format!("invalid field type `{Type}`: {Diagnostic}"));
	}

	let mut Collector = Registry_Collector { Text:&Text, Out:None };

	Collector.visit_program(&Parsed.program);

	Ok(Collector.Out)
}

/// Collects the type argument of a `LanguageFeatureRegistry<T>` reference.
struct Registry_Collector<'a> {
	Text:&'a str,

	Out:Option<String>,
}

impl<'a> Visit<'a> for Registry_Collector<'a> {
	fn visit_ts_type_reference(&mut self, It:&TSTypeReference<'a>) {
		if let TSTypeName::IdentifierReference(Name) = &It.type_name {
			if Name.name.as_str() == "LanguageFeatureRegistry" {
				if let Some(Arguments) = &It.type_arguments {
					if let Some(First) = Arguments.params.first() {
						let Span = First.span();

						let Start = (Span.start as usize).min(self.Text.len());

						let End = (Span.end as usize).min(self.Text.len());

						if let Some(Slice) = self.Text.get(Start..End) {
							self.Out = Some(
								Slice
									.split_whitespace()
									.collect::<Vec<_>>()
									.join(" "),
							);
						}
					}
				}
			}
		}

		walk::walk_ts_type_reference(self, It);
	}
}
