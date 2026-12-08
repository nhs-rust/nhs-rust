const ORIGIN = 'https://nhs-rust.github.io';

const xmlEscape = (s: string) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');

/** Encode each path segment (native-script slugs) for a sitemap <loc>. */
const loc = (path: string) => ORIGIN + path.split('/').map(encodeURIComponent).join('/');

export const sitemap = (paths: string[]) =>
	new Response(
		'<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n' +
			paths.map((p) => `  <url><loc>${xmlEscape(loc(p))}</loc></url>\n`).join('') +
			'</urlset>\n',
		{ headers: { 'Content-Type': 'application/xml' } }
	);
