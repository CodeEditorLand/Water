// Synthetic extension helpers: sample values, workspace edit and error text.
// Compiled by Rest at build time (Compile::Probe!) into
// Extension::Synthetic::Helpers::Text and appended to extension.js after the
// compiled Extension.ts driver (so VSCode is already in module scope).

function __WaterSyntheticDescribe(Error: any): string {
	if (!Error) return "";

	return Error && Error.message
		? String(Error.message).slice(0, 160)
		: String(Error).slice(0, 160);
}

function __WaterSyntheticUri(): any {
	return VSCode.Uri.parse("file:///water/synthetic.ts");
}

function __WaterSyntheticPosition(): any {
	return new VSCode.Position(0, 0);
}

function __WaterSyntheticRange(): any {
	return new VSCode.Range(0, 0, 0, 0);
}

function __WaterSyntheticLocation(): any {
	return new VSCode.Location(
		__WaterSyntheticUri(),

		__WaterSyntheticPosition(),
	);
}

function __WaterSyntheticWorkspaceEdit(): any {
	if (typeof VSCode.WorkspaceEdit === "function") {
		return new VSCode.WorkspaceEdit();
	}

	return { changes: {} };
}
