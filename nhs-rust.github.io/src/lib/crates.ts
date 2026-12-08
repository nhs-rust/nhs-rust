import generated from './generated/crates.json';

export type Crate = { name: string; path: string; purpose: string };

// The umbrella crate first, then the rest by name.
export const crates: Crate[] = [...(generated as Crate[])].sort(
	(a, b) => (a.name === 'nhs' ? -1 : b.name === 'nhs' ? 1 : a.name.localeCompare(b.name))
);
