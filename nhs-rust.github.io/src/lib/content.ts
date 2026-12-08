import generated from './generated/content.json';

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

const data = generated as { defaultLocale: string; locales: Locale[] };

export const defaultLocale = data.defaultLocale;

/** All locales, sorted by code (-001 sorts before letter regions). */
export const locales = (): Locale[] => [...data.locales].sort((a, b) => a.code.localeCompare(b.code));

export const localeCodes = (): string[] => locales().map((l) => l.code);

export const getLocale = (code: string): Locale | undefined => data.locales.find((l) => l.code === code);

export const homePath = (code: string): string => `/locales/${code}/`;

export const topicPath = (code: string, slug: string): string => `/locales/${code}/topics/${slug}/`;

/** "This page, in locale X": the page with the same peer id there, else that locale's home. */
export function peerPath(code: string, peer: string | undefined): string {
	const l = getLocale(code);
	if (!l) return '/';
	if (!peer || l.home.peer === peer) return homePath(code);
	const t = l.topics.find((t) => t.peer === peer);
	return t ? topicPath(code, t.slug) : homePath(code);
}

/** Every page path in a locale. */
export const localePaths = (code: string): string[] => {
	const l = getLocale(code);
	return l ? [homePath(code), ...l.topics.map((t) => topicPath(code, t.slug))] : [];
};
