export interface PolicyRow {

	readonly channel: string;

	readonly effect:
		"External" | "Interactive" | "Mutating" | "Notify" | "Pure" | "Read";

	readonly skip: boolean;

	readonly strategy: "Fuzz" | "Mock" | "Sandbox" | "Skip";

	readonly surface: string;
}

export const POLICY_TABLE = __TABLE__;

export type PolicyEntry = (typeof POLICY_TABLE)[number];

export type PolicySurface = PolicyEntry["surface"];

export const POLICY_SURFACES: readonly PolicySurface[] = __SURFACES__;

export const POLICY_BY_SURFACE: Readonly<Record<PolicySurface, PolicyRow>> =
	__MAP__;

export function FindPolicy(Surface: PolicySurface): PolicyRow | undefined {

	return POLICY_BY_SURFACE[Surface];
}
