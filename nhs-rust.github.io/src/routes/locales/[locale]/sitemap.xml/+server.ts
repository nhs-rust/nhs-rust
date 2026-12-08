import { error } from '@sveltejs/kit';
import type { RequestHandler, EntryGenerator } from './$types';
import { sitemap } from '#lib/sitemap.js';
import { getLocale, localeCodes, localePaths } from '#lib/content.js';

export const prerender = true;

export const entries: EntryGenerator = () => localeCodes().map((locale) => ({ locale }));

export const GET: RequestHandler = ({ params }) => {
	if (!getLocale(params.locale)) error(404, 'Unknown locale');
	return sitemap(localePaths(params.locale));
};
