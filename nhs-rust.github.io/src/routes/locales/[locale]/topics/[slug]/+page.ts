import { error } from '@sveltejs/kit';
import type { PageLoad, EntryGenerator } from './$types';
import { loadLocale, locales } from '#lib/content.js';

export const entries: EntryGenerator = () =>
	locales().flatMap((l) => l.topics.map((t) => ({ locale: l.code, slug: t.slug })));

export const load: PageLoad = async ({ params, parent }) => {
	await parent();
	const locale = await loadLocale(params.locale);
	if (!locale) error(404, 'Unknown locale');
	const index = locale.topics.findIndex((t) => t.slug === params.slug);
	if (index === -1) error(404, 'Unknown topic');
	const topic = locale.topics[index];
	return {
		topic,
		home: locale.home,
		position: index + 1,
		total: locale.topics.length,
		previous: locale.topics[index - 1] ?? null,
		next: locale.topics[index + 1] ?? null,
		peer: topic.peer,
		title: `${topic.title} · ${locale.home.title}`
	};
};
