/**
 * # Water/Policy/Test/Fixtures/TestCorroborate.ts: fixture test file with interactive and mock evidence
 *
 * @module Water/Policy/Test/Fixtures/TestCorroborate
 *
 * ## Contract
 *
 * - Calls `window.showQuickPick` and `window.showInformationMessage` (interactive).
 * - Uses `mock<MainThreadQuickOpenShape>` and `test.skip` (mock and skip).
 *
 * ## Limits
 *
 * - Test fixture only: not valid standalone without ambient VS Code test globals.
 */

suite("corroborate", () => {
	test("interactive", async () => {
		const picked = await window.showQuickPick(["a", "b"]);

		const shape = mock<MainThreadQuickOpenShape>();

		window.showInformationMessage(String(picked) + String(shape));

		return picked;
	});

	test.skip("skipped", () => {
		return;
	});
});
