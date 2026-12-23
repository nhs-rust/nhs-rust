import indexData from './generated/locales-index.json';
import { bcp47, isWorld, languageOf } from './locales.js';

export type HomeSummary = {
	peer: string;
	title: string;
	subheadline: string;
};
export type TopicSummary = { slug: string; peer: string; title: string };
export type LocaleSummary = { code: string; home: HomeSummary; topics: TopicSummary[] };

export type Home = {
	peer: string;
	title: string;
	subheadline: string;
	intro: string;
	translations: string;
	bodyHtml: string;
};
export type Topic = { slug: string; peer: string; title: string; bodyHtml: string };
export type Locale = { code: string; home: Home; topics: Topic[] };

const data = indexData as { defaultLocale: string; locales: LocaleSummary[] };
const localeModules = import.meta.glob<{ default: Locale }>('./generated/locales/*.json');

export const defaultLocale = data.defaultLocale;

/** All locales (lightweight summaries), sorted by code (-001 sorts before letter regions). */
export const locales = (): LocaleSummary[] =>
	[...data.locales].sort((a, b) => a.code.localeCompare(b.code));

export const localeCodes = (): string[] => locales().map((l) => l.code);

export const getLocale = (code: string): LocaleSummary | undefined =>
	data.locales.find((l) => l.code === code);

/** Dynamically load a single locale's full rendered content JSON. */
export async function loadLocale(code: string): Promise<Locale | undefined> {
	const loader = localeModules[`./generated/locales/${code}.json`];
	if (!loader) return undefined;
	const mod = await loader();
	return mod.default;
}

export const homePath = (code: string): string => `/locales/${code}/`;

export const topicPath = (code: string, slug: string): string =>
	`/locales/${code}/topics/${slug}/`;

/** "This page, in locale X": the page with the same peer id there, else that locale's home. */
export function peerPath(code: string, peer: string | undefined): string {
	const l = getLocale(code);
	if (!l) return '/';
	if (!peer || l.home.peer === peer) return homePath(code);
	const t = l.topics.find((t) => t.peer === peer);
	return t ? topicPath(code, t.slug) : homePath(code);
}

/**
 * This page's versions in every language, for `hreflang`. Search engines accept
 * only country codes there, so the World locales (`en-001`) give the bare
 * language (`en`).
 */
export function alternates(peer: string | undefined): { hreflang: string; path: string }[] {
	const isHome = !peer || locales().some((l) => l.home.peer === peer);
	return [
		...localeCodes().map((code) => ({
			hreflang: isWorld(code) ? languageOf(code) : bcp47(code),
			path: peerPath(code, peer)
		})),
		{ hreflang: 'x-default', path: isHome ? '/' : peerPath(defaultLocale, peer) }
	];
}

/** Every page path in a locale. */
export const localePaths = (code: string): string[] => {
	const l = getLocale(code);
	return l ? [homePath(code), ...l.topics.map((t) => topicPath(code, t.slug))] : [];
};
