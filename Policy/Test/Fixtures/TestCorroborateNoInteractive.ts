/**
 * # Water/Policy/Test/Fixtures/TestCorroborateNoInteractive.ts: fixture test file without interactive evidence
 *
 * @module Water/Policy/Test/Fixtures/TestCorroborateNoInteractive
 *
 * ## Contract
 *
 * - Uses only `test.skip` and `mock<MainThreadQuickOpenShape>`, never an interactive API.
 *
 * ## Limits
 *
 * - Test fixture only: proves `Mock` rows are dropped from files without interactive references.
 */

suite("corroborate-no-interactive", () => {
	test.skip("skipped only", () => {
		const shape = mock<MainThreadQuickOpenShape>();

		return shape;
	});
});
