#[repr(u8)]
pub enum Enum {
	Completion = 0,

	Hover = 1,

	Definition = 2,

	TypeDefinition = 3,

	Implementation = 4,

	References = 5,

	CodeAction = 6,

	DocumentFormatting = 7,

	DocumentLink = 8,

	InlayHint = 9,

	SemanticTokens = 10,

	Color = 11,

	DocumentDropEdit = 12,

	InlineCompletion = 13,

	CallHierarchy = 14,

	WorkspaceSymbol = 15,

	FileDecoration = 16,
}
