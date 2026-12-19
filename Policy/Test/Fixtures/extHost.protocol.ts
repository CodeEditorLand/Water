export interface MainThreadQuickOpenShape {
	$showQuickPick(options: QuickPickOptions): Thenable<string | undefined>;
}

export interface MainThreadBulkEditsShape {
	$tryApplyWorkspaceEdit(edit: WorkspaceEdit): Thenable<boolean>;
}

export const MainContext = {
	MainThreadQuickOpen: createProxyIdentifier<MainThreadQuickOpenShape>('MainThreadQuickOpen'),
	MainThreadBulkEdits: createProxyIdentifier<MainThreadBulkEditsShape>('MainThreadBulkEdits'),
};
