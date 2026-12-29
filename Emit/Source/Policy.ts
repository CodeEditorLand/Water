export interface PolicyRow {
	readonly channel: string;

	readonly effect:
		| "External"
		| "Interactive"
		| "Mutating"
		| "Notify"
		| "Pure"
		| "Read";

	readonly skip: boolean;

	readonly strategy: "Fuzz" | "Mock" | "Sandbox" | "Skip";

	readonly surface: string;
}

export const POLICY_TABLE = __TABLE__;

export type PolicyEntry = (typeof POLICY_TABLE)[number];

export type PolicySurface = PolicyEntry["surface"];

export const POLICY_SURFACES: readonly PolicySurface[] = POLICY_TABLE.map(
	(Row) => Row.surface,
);

export const POLICY_BY_SURFACE: Readonly<Record<PolicySurface, PolicyRow>> =
	Object.fromEntries(
		POLICY_TABLE.map((Row) => [Row.surface, Row]),
	) as unknown as Readonly<Record<PolicySurface, PolicyRow>>;

export function FindPolicy(Surface: PolicySurface): PolicyRow | undefined {
	return POLICY_BY_SURFACE[Surface];
}
