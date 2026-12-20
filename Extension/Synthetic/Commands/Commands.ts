/**
 * # Water/Extension/Synthetic/Commands/Commands.ts: synthetic command registration function template
 *
 * @module Water/Extension/Synthetic/Commands
 *
 * ## Contract
 *
 * - `__WaterSyntheticCommands() -> any[]`: returns the command disposables after Rest's `Compile::Probe!` substitutes `WATERCOMMANDS` with generated command pushes.
 *
 * ## Limits
 *
 * - Not a runnable module on its own; the placeholder must be substituted first.
 */

/** Build the list of synthetic command disposables. */
function __WaterSyntheticCommands() {

	const Commands = [];

	WATERCOMMANDS;

	return Commands;
}
