/**
 * # Water/Extension/Synthetic/Method/Method.ts: synthetic per-method call-site template
 *
 * @module Water/Extension/Synthetic/Method
 *
 * ## Contract
 *
 * - Template body defines `__WaterSynthetic_<Method>()`, which calls `VSCode.languages.<Method>(<Args>)`; Rest's `Compile::Probe!` substitutes `WATERMETHOD` and `WATERARGS` from schema facts before compiling it into `Extension::Synthetic::Method_Text`.
 *
 * ## Limits
 *
 * - Not a runnable module on its own; the placeholders must be substituted first.
 */

function __WaterSynthetic_WATERMETHOD() {

	return VSCode.languages.WATERMETHOD(WATERARGS);
}
