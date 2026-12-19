export function A(): Thenable<string | undefined> {
	return B();
}

export function B(): Thenable<string | undefined> {
	const proxy = rpc.getProxy(MainContext.MainThreadQuickOpen);
	return proxy.$showQuickPick({});
}
