export interface MainThreadQuickOpenShape {
	$showQuickPick(options: QuickPickOptions): Thenable<string | undefined>;
}

export interface MainThreadBulkEditsShape {
	$tryApplyWorkspaceEdit(edit: WorkspaceEdit): Thenable<boolean>;
}

export const MainContext = {
	MainThreadBulkEdits: createProxyIdentifier<MainThreadBulkEditsShape>(
		"MainThreadBulkEdits",
	),

	MainThreadQuickOpen: createProxyIdentifier<MainThreadQuickOpenShape>(
		"MainThreadQuickOpen",
	),
};
