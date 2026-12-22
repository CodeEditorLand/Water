/**
 * # Water/Policy/Test/Fixtures/extHost.protocol.ts: fixture proxy identifiers for ext-host tests
 *
 * @module Water/Policy/Test/Fixtures/extHost.protocol
 *
 * ## Contract
 *
 * - `MainThreadQuickOpenShape`: declares `$showQuickPick(<Options>) -> Thenable<string | undefined>`.
 * - `MainThreadBulkEditsShape`: declares `$tryApplyWorkspaceEdit(<Edit>) -> Thenable<boolean>`.
 * - `MainContext`: exposes the `MainThreadBulkEdits` and `MainThreadQuickOpen` proxy identifiers.
 *
 * ## Limits
 *
 * - Test fixture only: relies on ambient `createProxyIdentifier`, `QuickPickOptions` and `WorkspaceEdit` types.
 */

/** Shape of the main-thread quick-open proxy. */
export interface MainThreadQuickOpenShape {

	$showQuickPick(options: QuickPickOptions): Thenable<string | undefined>;
}

/** Shape of the main-thread bulk-edits proxy. */
export interface MainThreadBulkEditsShape {

	$tryApplyWorkspaceEdit(edit: WorkspaceEdit): Thenable<boolean>;
}

/** Proxy identifiers used by the ext-host fixtures. */
export const MainContext = {

	MainThreadBulkEdits: createProxyIdentifier<MainThreadBulkEditsShape>(
		"MainThreadBulkEdits",
	),

	MainThreadQuickOpen: createProxyIdentifier<MainThreadQuickOpenShape>(
		"MainThreadQuickOpen",
	),
};
