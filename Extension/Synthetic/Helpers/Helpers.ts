/**
 * # Water/Extension/Synthetic/Helpers/Helpers.ts: synthetic extension helpers for sample values, edits and error text
 *
 * @module Water/Extension/Synthetic/Helpers
 *
 * ## Contract
 *
 * - `__WaterSyntheticDescribe(<Error>) -> string`: bounded (160 chars) error text.
 * - `__WaterSyntheticUri()`, `__WaterSyntheticPosition()`, `__WaterSyntheticRange()`, `__WaterSyntheticLocation()`: sample VS Code values.
 * - `__WaterSyntheticWorkspaceEdit() -> any`: a real `WorkspaceEdit` when available, else `{ changes: {} }`.
 * - `__WaterSyntheticDispose(<Resource>) -> void`: calls `Resource.dispose()` when it is a function, swallowing errors.
 *
 * ## Limits
 *
 * - Compiled by Rest at build time into `Extension::Synthetic::Helpers::Text` and appended after `Extension.ts`, so it relies on `VSCode` already being in module scope.
 * - Not a runnable module on its own.
 */

/** Return a short message (160 chars) for a thrown value. */
function __WaterSyntheticDescribe(Error: any): string {

	if (!Error) return "";

	return Error && Error.message
		? String(Error.message).slice(0, 160)

		: String(Error).slice(0, 160);
}

/** Sample file URI for synthetic calls. */
function __WaterSyntheticUri(): any {

	return VSCode.Uri.parse("file:///water/synthetic.ts");
}

/** Sample zero position for synthetic calls. */
function __WaterSyntheticPosition(): any {

	return new VSCode.Position(0, 0);
}

/** Sample zero range for synthetic calls. */
function __WaterSyntheticRange(): any {

	return new VSCode.Range(0, 0, 0, 0);
}

/** Sample location at the sample URI and position. */
function __WaterSyntheticLocation(): any {

	return new VSCode.Location(
		__WaterSyntheticUri(),

		__WaterSyntheticPosition(),
	);
}

/** Dispose a synthetic resource when it exposes a callable `dispose`. */
function __WaterSyntheticDispose(Resource: any): void {

	if (Resource && typeof Resource.dispose === "function") {
		try {
			Resource.dispose();
		} catch (Error) {}
	}
}

/** Build a `WorkspaceEdit` when VS Code provides the constructor, else a plain stub. */
function __WaterSyntheticWorkspaceEdit(): any {

	if (typeof VSCode.WorkspaceEdit === "function") {
		return new VSCode.WorkspaceEdit();
	}

	return { changes: {} };
}
