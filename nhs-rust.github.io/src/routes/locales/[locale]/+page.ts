import type { PageLoad, EntryGenerator } from './$types';
import { getLocale, localeCodes } from '#lib/content.js';

export const entries: EntryGenerator = () => localeCodes().map((locale) => ({ locale }));

export const load: PageLoad = async ({ params, parent }) => {
	await parent();
	const locale = getLocale(params.locale)!;
	return {
		home: locale.home,
		topics: locale.topics,
		peer: locale.home.peer,
		title: `${locale.home.title}: ${locale.home.subheadline.replace(/<[^>]*>/g, '')}`
	};
};
