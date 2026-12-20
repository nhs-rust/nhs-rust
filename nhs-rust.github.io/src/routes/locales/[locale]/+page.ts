import { error } from '@sveltejs/kit';
import type { PageLoad, EntryGenerator } from './$types';
import { loadLocale, localeCodes } from '#lib/content.js';

export const entries: EntryGenerator = () => localeCodes().map((locale) => ({ locale }));

export const load: PageLoad = async ({ params, parent }) => {
	await parent();
	const locale = await loadLocale(params.locale);
	if (!locale) error(404, 'Unknown locale');
	return {
		home: locale.home,
		topics: locale.topics,
		peer: locale.home.peer,
		title: `${locale.home.title}: ${locale.home.subheadline.replace(/<[^>]*>/g, '')}`
	};
};
