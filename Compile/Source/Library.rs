//! # Compile: Water's own proc macro
//!
//! ## Contract
//!
//! - `Probe(Input:TokenStream) -> TokenStream`: parses one string literal,
//!   resolves it against `CARGO_MANIFEST_DIR`, compiles that TypeScript file
//!   with Rest through a local tokio runtime, reads the emitted `<stem>.js`,
//!   and expands to the JavaScript as a string literal.
//! - `Template(Input:TokenStream) -> TokenStream`: parses one string literal,
//!   resolves it against `CARGO_MANIFEST_DIR`, reads the TypeScript template,
//!   compiles it with Rest to validate it, and expands to the original
//!   TypeScript source as a string literal so the caller can substitute its
//!   `__<Name>__` parameters at run time.
//! - Refuses input that is not a string literal, a missing
//!   `CARGO_MANIFEST_DIR`, a missing source file, a tokio runtime build
//!   failure, a Rest compile failure, or a missing emitted `.js` with a
//!   `syn::Error` compile error (mechanism: `syn::Error::to_compile_error`).
//!
//! ## Limits
//!
//! - Hard-codes `esmodule` module format and excludes `node_modules` and
//!   `.d.ts`; it does not expose compile options.
//! - Does not guarantee cleanup of the temporary `WaterCompile-<pid>-<stem>`
//!   directory when compilation fails.
//! - `Template` validates the template with Rest's transpile; the substituted
//!   output is validated by the generator's own TypeScript check.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::path::{Path, PathBuf};

use proc_macro::TokenStream;

/// Resolves `Literal` against `CARGO_MANIFEST_DIR`, refusing a missing
/// manifest or source file.
fn Resolve(Literal:&syn::LitStr) -> Result<PathBuf, syn::Error> {
	let Relative = Literal.value();

	let Manifest = match std::env::var("CARGO_MANIFEST_DIR") {
		Ok(Item) => PathBuf::from(Item),

		Err(_) => {
			return Err(syn::Error::new(
				Literal.span(),
				"CARGO_MANIFEST_DIR is not set",
			));
		},
	};

	let Source = Manifest.join(&Relative);

	if !Source.exists() {
		return Err(syn::Error::new(
			Literal.span(),
			format!("Probe source not found: {}", Source.display()),
		));
	}

	Ok(Source)
}

/// Compiles `Source` with Rest through a local tokio runtime and returns the
/// emitted JavaScript text.
fn Compile(Source:&Path, Literal:&syn::LitStr) -> Result<String, syn::Error> {
	let Dir = Source
		.parent()
		.map(|Item| Item.to_path_buf())
		.unwrap_or_else(|| Source.to_path_buf());

	let Stem = Source
		.file_stem()
		.and_then(|Item| Item.to_str())
		.unwrap_or("Probe")
		.to_string();

	let Out = std::env::temp_dir().join(format!(
		"WaterCompile-{}-{}",
		std::process::id(),
		Stem
	));

	let _ = std::fs::remove_dir_all(&Out);

	let _ = std::fs::create_dir_all(&Out);

	let mut Config = Rest::Configuration::Compiler::Struct::default();

	Config.Module = "esmodule".to_string();

	Config.ModuleFormat =
		Rest::Configuration::ModuleFormat::Enum::Parse("esmodule");

	let Options = Rest::Configuration::Compile::Struct {
		Config,
		Entry:vec![vec![Dir.to_string_lossy().to_string()]],
		Exclude:vec!["node_modules".to_string(), ".d.ts".to_string()],
		Output:Out.to_string_lossy().to_string(),
		..Rest::Configuration::Compile::Struct::default()
	};

	let Runtime = tokio::runtime::Builder::new_multi_thread()
		.enable_all()
		.build()
		.map_err(|Error| {
			syn::Error::new(Literal.span(), format!("tokio runtime: {}", Error))
		})?;

	if let Err(Error) =
		Runtime.block_on(Rest::Compiler::Run::Fn(Options, false))
	{
		return Err(syn::Error::new(
			Literal.span(),
			format!("Rest compile failed for {}: {}", Source.display(), Error),
		));
	}

	let Compiled = Out.join(format!("{}.js", Stem));

	let Text = std::fs::read_to_string(&Compiled).map_err(|Error| {
		syn::Error::new(
			Literal.span(),
			format!("Rest did not emit {}: {}", Compiled.display(), Error),
		)
	})?;

	let _ = std::fs::remove_dir_all(&Out);

	Ok(Text)
}

/// Compiles the TypeScript file at `Input` with Rest (library call) and
/// expands to the emitted JavaScript text.
#[proc_macro]
pub fn Probe(Input:TokenStream) -> TokenStream {
	let Literal = match syn::parse::<syn::LitStr>(Input) {
		Ok(Item) => Item,

		Err(Error) => return Error.to_compile_error().into(),
	};

	let Source = match Resolve(&Literal) {
		Ok(Item) => Item,

		Err(Error) => return Error.to_compile_error().into(),
	};

	let Text = match Compile(&Source, &Literal) {
		Ok(Item) => Item,

		Err(Error) => return Error.to_compile_error().into(),
	};

	let TextLiteral = proc_macro2::Literal::string(&Text);

	quote::quote! { #TextLiteral }.into()
}

/// Compiles the TypeScript template at `Input` with Rest to validate it and
/// expands to the original TypeScript source as a string literal.
#[proc_macro]
pub fn Template(Input:TokenStream) -> TokenStream {
	let Literal = match syn::parse::<syn::LitStr>(Input) {
		Ok(Item) => Item,

		Err(Error) => return Error.to_compile_error().into(),
	};

	let Source = match Resolve(&Literal) {
		Ok(Item) => Item,

		Err(Error) => return Error.to_compile_error().into(),
	};

	let Text = match std::fs::read_to_string(&Source) {
		Ok(Item) => Item,

		Err(Error) => {
			return syn::Error::new(
				Literal.span(),
				format!(
					"Probe source unreadable: {}: {}",
					Source.display(),
					Error
				),
			)
			.to_compile_error()
			.into();
		},
	};

	if let Err(Error) = Compile(&Source, &Literal) {
		return Error.to_compile_error().into();
	}

	let TextLiteral = proc_macro2::Literal::string(&Text);

	quote::quote! { #TextLiteral }.into()
}
