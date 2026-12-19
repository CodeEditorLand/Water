// Synthetic command push template. Compiled by Rest at build time
// (Compile::Probe!) into Extension::Synthetic::Command_Text; Rust substitutes
// the WATERMETHOD placeholder with the exact schema method name.

Commands.push(
	VSCode.commands.registerCommand("waterProbe.call.WATERMETHOD", () =>
		__WaterSyntheticCall(
			"VSCodeAPI/languages/WATERMETHOD",

			__WaterSyntheticCalls.WATERMETHOD,
		),
	),
);
