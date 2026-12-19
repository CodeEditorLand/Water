// Synthetic per-method call-site template. Compiled by Rest at build time
// (Compile::Probe!) into Extension::Synthetic::Method_Text; Rust substitutes
// the WATERMETHOD and WATERARGS placeholders from schema facts.

function __WaterSynthetic_WATERMETHOD() {
	return VSCode.languages.WATERMETHOD(WATERARGS);
}
