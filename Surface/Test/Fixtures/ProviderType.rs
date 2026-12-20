//! # Surface/Test/Fixtures/ProviderType: provider-kind fixture enum
//!
//! ## Contract
//!
//! - `Enum` is a `#[repr(u8)]` fixture with 17 provider kinds, `Completion`
//!   through `FileDecoration` (0-16).
//!
//! ## Limits
//!
//! - Test fixture only; no serde or `Display` representation.
//! - Values are positional fixture identities, not wire codes.

/// Provider kinds used by the surface test fixture.
#[repr(u8)]
pub enum Enum {

	/// Completion provider.
	Completion = 0,

	/// Hover provider.
	Hover = 1,

	/// Definition provider.
	Definition = 2,

	/// Type-definition provider.
	TypeDefinition = 3,

	/// Implementation provider.
	Implementation = 4,

	/// References provider.
	References = 5,

	/// Code-action provider.
	CodeAction = 6,

	/// Document-formatting provider.
	DocumentFormatting = 7,

	/// Document-link provider.
	DocumentLink = 8,

	/// Inlay-hint provider.
	InlayHint = 9,

	/// Semantic-tokens provider.
	SemanticTokens = 10,

	/// Color provider.
	Color = 11,

	/// Document-drop-edit provider.
	DocumentDropEdit = 12,

	/// Inline-completion provider.
	InlineCompletion = 13,

	/// Call-hierarchy provider.
	CallHierarchy = 14,

	/// Workspace-symbol provider.
	WorkspaceSymbol = 15,

	/// File-decoration provider.
	FileDecoration = 16,
}
