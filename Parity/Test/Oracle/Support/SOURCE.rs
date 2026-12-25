//! # Parity::Test::Oracle::Support::SOURCE: SOURCE

//! ## Contract
//!
//! - Leaf `Support::SOURCE` of `Parity::Test::Oracle`; the parent router
//!   contract applies.

/// Test file content with one suite, two tests, one skipped test, an
/// interactive call, a mock and `.skip()` calls.
pub const Const:&str = "\
suite('Alpha', () => {
	test('one', () => {
		vscode.window.showInformationMessage('hi');
		mock('thing');
		runner.skip();
	});
	test.skip('two', () => {});
});
";
