declare module "vscode" {

	export namespace window {
		export function showInformationMessage<T extends string>(
			message: string,
			...items: T[]
		): Thenable<T | undefined>;

		export function showInformationMessage<T extends string>(
			message: string,

			options: MessageOptions,
			...items: T[]
		): Thenable<T | undefined>;

		export function showTextDocument(
			document: TextDocument,

			column?: ViewColumn,
		): Thenable<TextEditor>;
	}

	export namespace workspace {
		export function openTextDocument(uri: Uri): Thenable<TextDocument>;
	}

	export namespace commands {
		export function executeCommand<T = unknown>(
			command: string,
			...rest: any[]
		): Thenable<T>;
	}

	namespace comments {
		export function createCommentController(
			id: string,

			label: string,
		): CommentController;
	}
}
