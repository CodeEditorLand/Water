export interface MainContextShapeRow {
	readonly Corroborated: boolean;

	readonly Methods: readonly string[];

	readonly Product: boolean;

	readonly Relay: number;

	readonly Shape: string;

	readonly State: string;

	readonly Surface: string;

	readonly Upstream: number;
}

export interface MainContextMethodRow {
	readonly Evidence: string;

	readonly Kind: "Relay" | "Upstream";

	readonly Method: string;

	readonly Shape: string;

	readonly Surface: string;
}

export const MAIN_CONTEXT_ROWS =
	[] as unknown as readonly MainContextShapeRow[];

export const MAIN_CONTEXT_METHODS =
	[] as unknown as readonly MainContextMethodRow[];

export const MAIN_CONTEXT_COUNT = 0;

export const METHOD_COUNT = 0;

export const RELAY_COUNT = 0;

export const UPSTREAM_COUNT = 0;

export const DIGEST = "";

export type MainContextShape = (typeof MAIN_CONTEXT_ROWS)[number];

export type MainContextMethod = (typeof MAIN_CONTEXT_METHODS)[number];

export const MAIN_CONTEXT_BY_SURFACE: Readonly<
	Record<string, MainContextShapeRow>
> = Object.fromEntries(
	MAIN_CONTEXT_ROWS.map((Row) => [Row.Surface, Row]),
) as unknown as Readonly<Record<string, MainContextShapeRow>>;

export function Find_Shape(Surface: string): MainContextShapeRow | undefined {
	return MAIN_CONTEXT_BY_SURFACE[Surface];
}

export const MAIN_CONTEXT_METHOD_BY_KEY: Readonly<
	Record<string, MainContextMethodRow>
> = Object.fromEntries(
	MAIN_CONTEXT_METHODS.map((Row) => [`${Row.Surface}/${Row.Method}`, Row]),
) as unknown as Readonly<Record<string, MainContextMethodRow>>;

export function Find_Method(
	Surface: string,

	Method: string,
): MainContextMethodRow | undefined {
	return MAIN_CONTEXT_METHOD_BY_KEY[`${Surface}/${Method}`];
}
