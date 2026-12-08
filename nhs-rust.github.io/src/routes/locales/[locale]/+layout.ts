import { error } from '@sveltejs/kit';
import type { LayoutLoad } from './$types';
import { getLocale } from '#lib/content.js';
import { ui } from '#lib/i18n.js';

// This locale's own title and wordmark override the root layout's canonical
// English ones for every route under /locales/<code>/.
export const load: LayoutLoad = ({ params }) => {
	const locale = getLocale(params.locale);
	if (!locale) error(404, 'Unknown locale');
	return {
		locale: locale.code,
		title: locale.home.title,
		brand: { name: locale.home.title, tagline: ui(locale.code).brandTagline }
	};
};
