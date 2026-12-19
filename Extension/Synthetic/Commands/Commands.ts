// Synthetic command registration function template. Compiled by Rest at build
// time (Compile::Probe!) into Extension::Synthetic::Commands_Text; Rust
// substitutes the WATERCOMMANDS placeholder with generated command pushes.

function __WaterSyntheticCommands() {
	const Commands = [];

	WATERCOMMANDS;

	return Commands;
}
