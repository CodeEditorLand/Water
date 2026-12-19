// Synthetic activation wrapper: preserves the Rest-compiled base activate,
// registers the schema-derived commands and runs the synthetic call list once.
// Compiled by Rest at build time (Compile::Probe!) into
// Extension::Synthetic::Wrapper::Text and appended to extension.js.

const __WaterSyntheticBaseActivate = exports.activate;

exports.activate = function (Context: any): void {
	if (typeof __WaterSyntheticBaseActivate === "function") {
		__WaterSyntheticBaseActivate(Context);
	}

	if (Context && Context.subscriptions) {
		Context.subscriptions.push(...__WaterSyntheticCommands());
	}

	setTimeout(() => {
		__WaterSyntheticRun().catch(() => undefined);
	}, 3000);
};
