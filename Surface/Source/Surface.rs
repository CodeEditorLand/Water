//! # Surface::Surface: generated FeatureSurface map (ProviderType -> VS Code surface)
//!
//! ## Contract
//!
//! - `Fn(<Common>, <Mountain>, <WaterDir>) -> Result<usize, String>`: parses
//!   `ProviderType::Enum` variants from
//!   `<Common>/Configuration/Source/LanguageFeature/DTO/ProviderType.rs`,
//!   parses the VS Code schema (`languageFeatures.ts`, `extHost.api.impl.ts`
//!   under the derived Land root's vendored Editor tree), derives the field ->
//!   `VSCodeAPI/languages/<method>` map, gates it, writes
//!   `<WaterDir>/Generated/Water/<Interface>.rs` and `.json`, and returns the
//!   map length.
//! - `Fn_With_Model(<Common>, <WaterDir>, <Model>) -> Result<usize, String>`:
//!   same generation from an already parsed schema model without re-parsing the
//!   Editor sources, for callers that reuse one model across stages.
//! - `Variant_Fields() -> &'static [(&'static str, &'static str)]`: the
//!   `ProviderType::Enum` variant -> exact `ILanguageFeaturesService` field
//!   table.
//! - `Provide_Methods() -> &'static [(&'static str, &'static str)]`: the
//!   `ProviderType::Enum` variant -> exact `extHost.protocol.ts`
//!   `ExtHostLanguageFeaturesShape` method for the primary provider call.
//! - `Prepare_Methods() -> &'static [(&'static str, &'static str)]`: the
//!   prepare operation -> exact `ExtHostLanguageFeaturesShape` method.
//! - `Gate_Protocol(<Map>, <ShapeMethods>, <Shape>) -> Result<(), String>`:
//!   naming gate requiring every method to be an exact `$` method of the named
//!   shape parsed from `extHost.protocol.ts`.
//! - `Map_Of(<Model>, <Variants>) -> Result<BBTreeMap<String, String>, String>`
//!   and `Map_With(<Model>, <Variants>, <Pairs>) -> Result<...>`: derive the
//!   exact field -> surface map from the parsed schema for the variants
//!   present; `Map_With` takes an explicit variant -> field table.
//! - `Gate(<Map>, <Model>, <Artifact>) -> Result<(), String>`: naming gate
//!   requiring `<Artifact>` to be a schema interface name, every map key a
//!   schema field name and every surface method a schema method name.
//! - `MUST` derive the artifact base name and generated function name from the
//!   parsed schema interface name, never hand-typed; keys are exact VS Code
//!   field names and values exact VS Code surfaces.
//! - `MUST` emit `Provide_Method` and `Prepare_Method` from exact
//!   `ExtHostLanguageFeaturesShape` methods parsed from `extHost.protocol.ts`;
//!   provider RPC names are never formatted from `ProviderType` display names.
//! - `MUST` clear previous `.rs` and `.json` files in `Generated/Water` before
//!   writing so a renamed artifact leaves no stale overlay.
//! - Refuses a missing or empty ProviderType file (`Source_Missing`), a missing
//!   schema interface, a mapped variant whose field or register method is
//!   absent or ambiguous, and any emitted identifier absent from the parsed
//!   schema (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `Generated/Water` is owned by this generator: all existing `.rs` and
//!   `.json` files there are deleted before writing.
//! - Variants absent from `Variant_Fields` or from the derived map fall through
//!   to `_ => None` in the generated function.
//! - The generated Rust function is guarded by `#[cfg(feature =
//!   "Water_Generated")]`.
//! - Input paths are fixed to the ProviderType path under `<Common>` and the
//!   vendored Editor tree under the derived Land root.
//! - `Map_Of` / `Map_With` only include variants present in `<Variants>`;
//!   unmapped pairs are skipped.
//!
//! Cohesive mechanism: the generator, map derivation, naming gate and private
//! helpers share the parsed schema model; splitting them would weaken the
//! schema-derived naming contract.

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use Schema::Schema::{Field, Method, Model};

/// Generates the FeatureSurface map into `<WaterDir>/Generated/Water/`.
///
/// # Errors
///
/// Returns `Source_Missing` when the ProviderType file is missing or empty or
/// the Land root cannot be derived, a schema or register-method error naming
/// the field (and variant where mapped), a naming-gate error listing every
/// violation, or a write error for the generated files.
pub fn Fn(
	Common:&Path,

	Mountain:&Path,

	WaterDir:&Path,
) -> Result<usize, String> {

	let Variants = Variants_From(Common)?;

	let Land = Land_Of(Common, Mountain)?;

	let Editor = Land
		.join("Dependency")
		.join("Microsoft")
		.join("Dependency")
		.join("Editor")
		.join("src");

	let Features = Editor
		.join("vs")
		.join("editor")
		.join("common")
		.join("services")
		.join("languageFeatures.ts");

	let ExtHost = Editor
		.join("vs")
		.join("workbench")
		.join("api")
		.join("common")
		.join("extHost.api.impl.ts");

	let Model = Schema::Schema::Parse::Fn(&Features, &ExtHost)?;

	let Shape_Methods = Protocol_Shape_Methods(&Editor)?;

	Generate(WaterDir, &Variants, &Model, &Shape_Methods)
}

/// Generates the FeatureSurface map into `<WaterDir>/Generated/Water/` from an
/// already parsed schema model, without re-parsing the Editor sources.
///
/// # Errors
///
/// Returns `Source_Missing` when the ProviderType file is missing or empty, a
/// schema or register-method error naming the field (and variant where
/// mapped), a naming-gate error listing every violation, or a write error for
/// the generated files.
pub fn Fn_With_Model(
	Common:&Path,

	WaterDir:&Path,

	Model:&Model,
) -> Result<usize, String> {

	let Variants = Variants_From(Common)?;

	let Land = Land_Of(Common, Common)?;

	let Editor = Land
		.join("Dependency")
		.join("Microsoft")
		.join("Dependency")
		.join("Editor")
		.join("src");

	let Shape_Methods = Protocol_Shape_Methods(&Editor)?;

	Generate(WaterDir, &Variants, Model, &Shape_Methods)
}

/// Reads every shape's exact `$` methods from
/// `<Editor>/vs/workbench/api/common/extHost.protocol.ts`.
///
/// # Errors
///
/// Returns `Source_Missing` when the protocol file cannot be read, or a parse
/// error naming the path and every diagnostic.
fn Protocol_Shape_Methods(
	Editor:&Path,
) -> Result<BBTreeMap<String, Vec<String>>, String> {

	let Protocol = Editor
		.join("vs")
		.join("workbench")
		.join("api")
		.join("common")
		.join("extHost.protocol.ts");

	let Text = Hosted::File::Read::Fn(&Protocol)
		.map_err(|_| format!("Source_Missing: {}", Protocol.display()))?;

	let Inventory =
		Schema::Schema::Inventory::Parse::Protocol(&Text, &Protocol)?;

	Ok(Inventory.Shape_Methods)
}

/// Reads the ProviderType variants, refusing a missing or empty file.
fn Variants_From(Common:&Path) -> Result<Vec<String>, String> {

	let ProviderType = Common
		.join("Configuration")
		.join("Source")
		.join("LanguageFeature")
		.join("DTO")
		.join("ProviderType.rs");

	let Text = Hosted::File::Read::Fn(&ProviderType)
		.map_err(|_| "Source_Missing".to_string())?;

	let Variants = Variants_Of(&Text);

	if Variants.is_empty() {
		return Err("Source_Missing".into());
	}

	Ok(Variants)
}

/// Generates the map and artifacts from parsed variants and schema model.
fn Generate(
	WaterDir:&Path,

	Variants:&[String],

	Model:&Model,

	Shape_Methods:&BBTreeMap<String, Vec<String>>,
) -> Result<usize, String> {

	let Interface =
		Model.Interfaces.first().ok_or("schema has no interface")?;

	let Artifact = Interface.Name.clone();

	let Map = Map_Of(Model, Variants)?;

	Gate(&Map, Model, &Artifact)?;

	Gate_Protocol(
		&{
			let Eliminated:BBTreeMap<String, String> = Provide_Methods()
				.iter()
				.map(|(Variant, Method)| {
					((*Variant).to_string(), (*Method).to_string())
				})
				.collect();

			Eliminated
		},

		Shape_Methods,

		"ExtHostLanguageFeaturesShape",
	)?;

	Gate_Protocol(
		&{
			let Eliminated:BBTreeMap<String, String> = Prepare_Methods()
				.iter()
				.map(|(Operation, Method)| {
					((*Operation).to_string(), (*Method).to_string())
				})
				.collect();

			Eliminated
		},

		Shape_Methods,

		"ExtHostLanguageFeaturesShape",
	)?;

	let mut Arms:Vec<proc_macro2::TokenStream> = Vec::new();

	for Variant in Variants.iter() {
		let Some((_, FieldName)) =
			Variant_Fields().iter().find(|(Name, _)| *Name == Variant.as_str())

		else {
			continue;
		};

		let Some(Surface) = Map.get(*FieldName) else {
			continue;
		};

		let VariantIdent = Hosted::Code::Ident::Fn(Variant);

		let Surface = Surface.as_str();

		Arms.push(quote::quote! {
			ProviderType::Enum::#VariantIdent => Some(#Surface)
		});
	}

	let mut ProvideArms:Vec<proc_macro2::TokenStream> = Vec::new();

	for Variant in Variants.iter() {
		let Some((_, Method)) = Provide_Methods()
			.iter()
			.find(|(Name, _)| *Name == Variant.as_str())

		else {
			continue;
		};

		let VariantIdent = Hosted::Code::Ident::Fn(Variant);

		let Method = *Method;

		ProvideArms.push(quote::quote! {
			ProviderType::Enum::#VariantIdent => Some(#Method)
		});
	}

	let PrepareArms:Vec<proc_macro2::TokenStream> = Prepare_Methods()
		.iter()
		.map(|(Operation, Method)| {
			let Operation = *Operation;

			let Method = *Method;

			quote::quote! {
				#Operation => Some(#Method)
			}
		})
		.collect();

	let Function = Hosted::Code::Ident::Fn(&Artifact);

	let Snippet = Hosted::Code::Render::Fn(
		quote::quote! {
			#[cfg(feature = "Water_Generated")]
			pub fn #Function(feature_type:ProviderType::Enum) -> Option<&'static str> {
				match feature_type {
					#(#Arms,)*
					_ => None,
				}
			}

			#[cfg(feature = "Water_Generated")]
			pub fn Provide_Method(feature_type:ProviderType::Enum) -> Option<&'static str> {
				match feature_type {
					#(#ProvideArms,)*
					_ => None,
				}
			}

			#[cfg(feature = "Water_Generated")]
			pub fn Prepare_Method(operation:&str) -> Option<&'static str> {
				match operation {
					#(#PrepareArms,)*
					_ => None,
				}
			}
		},

		"",
	);

	let Generated = WaterDir.join("Generated").join("Water");

	Hosted::File::Ensure::Fn(&Generated)?;

	// Generated/Water is owned by this generator: drop previous outputs before
	// writing so a renamed artifact cannot leave a stale overlay behind.
	if let Ok(Entries) = std::fs::read_dir(&Generated) {
		for Entry in Entries.flatten() {
			let Path = Entry.path();

			if matches!(
				Path.extension().and_then(|Extension| Extension.to_str()),

				Some("rs" | "json")
			) {
				let _ = std::fs::remove_file(Path);
			}
		}
	}

	Eliminate::Emit::Write(
		&Generated.join(format!("{Artifact}.rs")),

		&Snippet,

		"Water",
	)
	.map_err(|Each| Each.to_string())?;

	Hosted::JSON::Write::Fn(&Generated.join(format!("{Artifact}.json")), &Map)?;

	Ok(Map.len())
}

/// The `ProviderType::Enum` variant -> exact VS Code `ILanguageFeaturesService`
/// field table. Variants absent here have no language-feature schema field and
/// fall through to `_ => None`.
pub fn Variant_Fields() -> &'static [(&'static str, &'static str)] {

	&[
		("Completion", "completionProvider"),

		("Hover", "hoverProvider"),

		("SignatureHelp", "signatureHelpProvider"),

		("Definition", "definitionProvider"),

		("TypeDefinition", "typeDefinitionProvider"),

		("Implementation", "implementationProvider"),

		("References", "referenceProvider"),

		("DocumentHighlight", "documentHighlightProvider"),

		("DocumentSymbol", "documentSymbolProvider"),

		("CodeAction", "codeActionProvider"),

		("CodeLens", "codeLensProvider"),

		("DocumentFormatting", "documentFormattingEditProvider"),

		("DocumentRangeFormatting", "documentRangeFormattingEditProvider"),

		("OnTypeFormatting", "onTypeFormattingEditProvider"),

		("Rename", "renameProvider"),

		("DocumentLink", "linkProvider"),

		("Color", "colorProvider"),

		("FoldingRange", "foldingRangeProvider"),

		("Declaration", "declarationProvider"),

		("SelectionRange", "selectionRangeProvider"),

		("InlayHint", "inlayHintsProvider"),

		("SemanticTokens", "documentSemanticTokensProvider"),

		("DocumentRangeSemanticTokens", "documentRangeSemanticTokensProvider"),

		("LinkedEditingRange", "linkedEditingRangeProvider"),

		("EvaluatableExpression", "evaluatableExpressionProvider"),

		("InlineValues", "inlineValuesProvider"),

		("DocumentPasteEdit", "documentPasteEditProvider"),

		("DocumentDropEdit", "documentDropEditProvider"),

		("InlineCompletion", "inlineCompletionsProvider"),

		("MultiDocumentHighlight", "multiDocumentHighlightProvider"),

		("NewSymbolNames", "newSymbolNamesProvider"),

		("StructuralDiff", "structuralDiffProvider"),
	]
}

/// The `ProviderType::Enum` variant -> exact `extHost.protocol.ts`
/// `ExtHostLanguageFeaturesShape` method for the primary provider call.
///
/// Variants whose provider surface has several protocol methods (hierarchy
/// traversal) or a non-language-feature shape are absent; callers use explicit
/// protocol methods for those.
pub fn Provide_Methods() -> &'static [(&'static str, &'static str)] {

	&[
		("Completion", "$provideCompletionItems"),

		("Hover", "$provideHover"),

		("SignatureHelp", "$provideSignatureHelp"),

		("Definition", "$provideDefinition"),

		("TypeDefinition", "$provideTypeDefinition"),

		("Implementation", "$provideImplementation"),

		("References", "$provideReferences"),

		("DocumentHighlight", "$provideDocumentHighlights"),

		("DocumentSymbol", "$provideDocumentSymbols"),

		("WorkspaceSymbol", "$provideWorkspaceSymbols"),

		("CodeAction", "$provideCodeActions"),

		("CodeLens", "$provideCodeLenses"),

		("DocumentFormatting", "$provideDocumentFormattingEdits"),

		("DocumentRangeFormatting", "$provideDocumentRangeFormattingEdits"),

		("OnTypeFormatting", "$provideOnTypeFormattingEdits"),

		("Rename", "$provideRenameEdits"),

		("DocumentLink", "$provideDocumentLinks"),

		("Color", "$provideDocumentColors"),

		("FoldingRange", "$provideFoldingRanges"),

		("Declaration", "$provideDeclaration"),

		("SelectionRange", "$provideSelectionRanges"),

		("InlayHint", "$provideInlayHints"),

		("SemanticTokens", "$provideDocumentSemanticTokens"),

		("DocumentRangeSemanticTokens", "$provideDocumentRangeSemanticTokens"),

		("LinkedEditingRange", "$provideLinkedEditingRanges"),

		("EvaluatableExpression", "$provideEvaluatableExpression"),

		("InlineValues", "$provideInlineValues"),

		("DocumentPasteEdit", "$providePasteEdits"),

		("DocumentDropEdit", "$provideDocumentOnDropEdits"),

		("InlineCompletion", "$provideInlineCompletions"),

		("MultiDocumentHighlight", "$provideMultiDocumentHighlights"),

		("NewSymbolNames", "$provideNewSymbolNames"),

		("StructuralDiff", "$provideStructuralDiff"),
	]
}

/// The prepare operation -> exact `extHost.protocol.ts`
/// `ExtHostLanguageFeaturesShape` method.
pub fn Prepare_Methods() -> &'static [(&'static str, &'static str)] {

	&[
		("PrepareCallHierarchy", "$prepareCallHierarchy"),

		("PrepareRename", "$resolveRenameLocation"),

		("PrepareTypeHierarchy", "$prepareTypeHierarchy"),
	]
}

/// Derives the exact field -> `VSCodeAPI/languages/<method>` map from the
/// parsed schema for the ProviderType variants present.
///
/// # Errors
///
/// Returns an `Err` when the schema has no interface, a mapped field is
/// missing, or no unique register method resolves for a field.
pub fn Map_Of(
	Model:&Model,

	Variants:&[String],
) -> Result<BBTreeMap<String, String>, String> {

	Map_With(Model, Variants, Variant_Fields())
}

/// Derives the map using an explicit variant -> field table; `Map_Of` supplies
/// `Variant_Fields()`.
///
/// # Errors
///
/// Returns an `Err` when the schema has no interface, a mapped field is
/// missing, or no unique register method resolves for a field.
pub fn Map_With(
	Model:&Model,

	Variants:&[String],

	Pairs:&[(&str, &str)],
) -> Result<BBTreeMap<String, String>, String> {

	let Interface =
		Model.Interfaces.first().ok_or("schema has no interface")?;

	let Fields:BBTreeMap<&str, &Field> = Interface
		.Fields
		.iter()
		.map(|Field| (Field.Name.as_str(), Field))
		.collect();

	let mut Map:BBTreeMap<String, String> = BBTreeMap::new();

	for (Variant, FieldName) in Pairs.iter() {
		if !Variants.iter().any(|Name| Name == Variant) {
			continue;
		}

		let Some(Field) = Fields.get(FieldName).copied() else {
			return Err(format!(
				"schema missing field `{FieldName}` for ProviderType variant \
				 `{Variant}`"
			));
		};

		let Method = Resolve_Method(Field, &Model.Methods)?;

		Map.insert(
			Field.Name.clone(),

			format!("VSCodeAPI/{}/{}", Method.Namespace, Method.Name),
		);
	}

	Ok(Map)
}

/// Naming gate: every emitted identifier (artifact/function name, map keys and
/// surface method names) must be present in the parsed schema.
///
/// # Errors
///
/// Returns `Naming gate refused: ...` listing every violation when the
/// artifact is not an interface name, a key is not a field name, or a surface
/// method is not a method name.
pub fn Gate(
	Map:&BBTreeMap<String, String>,

	Model:&Model,

	Artifact:&str,
) -> Result<(), String> {

	let Interfaces:BBTreeSet<&str> = Model
		.Interfaces
		.iter()
		.map(|Interface| Interface.Name.as_str())
		.collect();

	let Fields:BBTreeSet<&str> = Model
		.Interfaces
		.iter()
		.flat_map(|Interface| {
			Interface.Fields.iter().map(|Field| Field.Name.as_str())
		})
		.collect();

	let Methods:BBTreeSet<&str> = Model
		.Interfaces
		.iter()
		.flat_map(|Interface| {
			Interface.Methods.iter().map(|Method| Method.Name.as_str())
		})
		.chain(Model.Methods.iter().map(|Method| Method.Name.as_str()))
		.collect();

	let mut Violations:Vec<String> = Vec::new();

	if !Interfaces.contains(Artifact) {
		Violations.push(format!(
			"artifact identifier `{Artifact}` is not a schema interface name"
		));
	}

	for (Key, Surface) in Map.iter() {
		if !Fields.contains(Key.as_str()) {
			Violations
				.push(format!("map key `{Key}` is not a schema field name"));
		}

		let Method = Surface.rsplit('/').next().unwrap_or("");

		if !Methods.contains(Method) {
			Violations.push(format!(
				"surface `{Surface}` method `{Method}` is not a schema method \
				 name"
			));
		}
	}

	if Violations.is_empty() {
		Ok(())
	} else {
		Err(format!("Naming gate refused: {}", Violations.join("; ")))
	}
}

/// Naming gate: every method must be an exact `$` method of `Shape` in the
/// parsed `extHost.protocol.ts` inventory.
///
/// # Errors
///
/// Returns `Naming gate refused: ...` listing every violation when the shape
/// is absent or a mapped method is not an exact shape method.
pub fn Gate_Protocol(
	Map:&BBTreeMap<String, String>,

	Shape_Methods:&BBTreeMap<String, Vec<String>>,

	Shape:&str,
) -> Result<(), String> {

	let Some(Exact) = Shape_Methods.get(Shape) else {
		return Err(format!(
			"Naming gate refused: shape `{Shape}` is not in extHost.protocol.ts"
		));
	};

	let mut Violations:Vec<String> = Vec::new();

	for (Key, Method) in Map.iter() {
		if !Exact.iter().any(|Name| Name == Method) {
			Violations.push(format!(
				"method `{Method}` for `{Key}` is not an exact `{Shape}` method"
			));
		}
	}

	if Violations.is_empty() {
		Ok(())
	} else {
		Err(format!("Naming gate refused: {}", Violations.join("; ")))
	}
}

/// Resolves the exact `languages.register*Provider` method for a schema field:
///
/// 1. `register` + upper-cased field name (`hoverProvider` ->
///    `registerHoverProvider`).
/// 2. A method whose `Target` contain that exact name (`codeActionProvider` ->
///    target `registerCodeActionProvider` -> method
///    `registerCodeActionsProvider`).
/// 3. `register` + the field's registry type argument (`completionProvider` /
///    `CompletionItemProvider` -> `registerCompletionItemProvider`).
/// 4. A method whose target or name ends with the field's registry type
///    argument (`linkProvider` / `LinkProvider` ->
///    `registerDocumentLinkProvider`).
fn Resolve_Method<'a>(
	Field:&Field,

	Methods:&'a [Method],
) -> Result<&'a Method, String> {

	let Exact = Register_Name(&Field.Name);

	if let Some(Method) = Methods.iter().find(|Method| Method.Name == Exact) {
		return Ok(Method);
	}

	if let Some(Method) = Methods
		.iter()
		.find(|Method| Method.Target.iter().any(|Target| Target == &Exact))

	{
		return Ok(Method);
	}

	let Some(TypeArgument) = Type_Argument(&Field.Type) else {
		return Err(format!(
			"cannot derive provider type from schema field `{}` type `{}`",

			Field.Name, Field.Type
		));
	};

	let Register_Type = format!("register{TypeArgument}");

	if let Some(Method) = Methods.iter().find(|Method| {
		Method.Name == Register_Type
			|| Method.Target.iter().any(|Target| Target == &Register_Type)
	}) {
		return Ok(Method);
	}

	let Matches:Vec<&Method> = Methods
		.iter()
		.filter(|Method| {
			Method.Name.ends_with(TypeArgument)

				|| Method
					.Target
					.iter()
					.any(|Target| Target.ends_with(TypeArgument))
		})
		.collect();

	match Matches.len() {
		1 => Ok(Matches[0]),

		0 => {
			Err(format!(
				"schema has no register method for field `{}` (type `{}`)",

				Field.Name, Field.Type
			))
		},

		_ => {
			Err(format!(
				"schema has ambiguous register methods for field `{}` (type \
				 `{}`): {}",
				Field.Name,

				Field.Type,

				Matches
					.iter()
					.map(|Method| Method.Name.as_str())
					.collect::<Vec<_>>()
					.join(", ")
			))
		},
	}
}

/// `register` + the field name with its first character upper-cased.
fn Register_Name(Field:&str) -> String {

	let mut Chars = Field.chars();

	match Chars.next() {
		Some(First) => {
			format!("register{}{}", First.to_ascii_uppercase(), Chars.as_str())
		},

		None => "register".to_string(),
	}
}

/// Extracts the trimmed generic argument between `<` and `>`, or `None` when
/// absent or empty.
fn Type_Argument(Type:&str) -> Option<&str> {

	let Open = Type.find('<')?;

	let Close = Type.rfind('>')?;

	if Close <= Open + 1 {
		return None;
	}

	let Inner = Type.get(Open + 1..Close)?.trim();

	if Inner.is_empty() { None } else { Some(Inner) }
}

/// The Land root, derived from the Common (or Mountain) element directory.
fn Land_Of(Common:&Path, Mountain:&Path) -> Result<PathBuf, String> {

	let Common = Hosted::File::Canonical::Fn(Common);

	let Mountain = Hosted::File::Canonical::Fn(Mountain);

	let FromCommon =
		Common.parent().and_then(Path::parent).map(Path::to_path_buf);

	FromCommon
		.or(Mountain.parent().and_then(Path::parent).map(Path::to_path_buf))
		.ok_or_else(|| "Source_Missing".to_string())
}

/// The `ProviderType::Enum` variant names with explicit discriminants, parsed
/// from Rust source with `syn`.
///
/// Returns an empty list when the source does not parse or has no top-level
/// `Enum` item.
fn Variants_Of(Text:&str) -> Vec<String> {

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
