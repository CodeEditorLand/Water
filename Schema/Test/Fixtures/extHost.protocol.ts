/**
 * # Water/Schema/Test/Fixtures/extHost.protocol.ts: minimal proxy identifier fixture
 *
 * @module Water/Schema/Test/Fixtures/extHost.protocol
 *
 * ## Contract
 *
 * - `MainThreadQuickOpenShape`: declares `$show(<Options>) -> Thenable<string | undefined>` and `$close() -> void`.
 * - `MainThreadRenamedShape`: declares `$run(<Edit>, <Token>) -> Promise<void>`.
 * - `MainContext`: exposes two `MainThread` proxy identifiers plus one `ExtHost` entry that must be ignored.
 *
 * ## Limits
 *
 * - Test fixture only: relies on ambient `createProxyIdentifier` and domain types.
 */

export interface MainThreadQuickOpenShape extends IDisposable {

	$show(options: QuickPickOptions): Thenable<string | undefined>;

	$close(): void;
}

export interface MainThreadRenamedShape {

	$run(edit: WorkspaceEdit, token?: CancellationToken): Promise<void>;
}

export interface ExtHostIgnoredShape {

	$ignored(): void;
}

export const MainContext = {

	ExtHostIgnored:
		createProxyIdentifier<ExtHostIgnoredShape>("ExtHostIgnored"),

	MainThreadAlias:
		createProxyIdentifier<MainThreadRenamedShape>("MainThreadRenamed"),

	MainThreadQuickOpen: createProxyIdentifier<MainThreadQuickOpenShape>(
		"MainThreadQuickOpen",
	),
};
