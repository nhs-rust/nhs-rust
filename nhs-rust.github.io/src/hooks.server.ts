import type { Handle } from '@sveltejs/kit/hooks';
import { bcp47, dirOf } from '#lib/locales.js';

// Set <html lang dir> from the URL, so every prerendered locale page is
// right before any script runs (Arabic needs dir="rtl").
export const handle: Handle = async ({ event, resolve }) => {
	const m = event.url.pathname.match(/^\/locales\/([^/]+)\//);
	const code = m ? decodeURIComponent(m[1]) : 'en-us';
	return resolve(event, {
		transformPageChunk: ({ html }) => html.replace('<html lang="en">', `<html lang="${bcp47(code)}" dir="${dirOf(code)}">`)
	});
};
