import type { LayoutLoad } from './$types';
import { ui } from '#lib/i18n.js';

// Prerender every route to a static file for GitHub Pages. Trailing slashes
// make the markdown's relative links (topics/<slug>/, ../<slug>/) resolve.
export const prerender = true;
export const trailingSlash = 'always';

// Locale-agnostic defaults; routes under /locales/<code>/ override them.
export const load: LayoutLoad = () => ({
	title: 'nhs-rust: UK NHS crates for Rust',
	brand: { name: 'nhs-rust', tagline: ui(null).brandTagline },
	locale: null as string | null,
	peer: undefined as string | undefined
});
