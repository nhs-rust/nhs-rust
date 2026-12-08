// See https://svelte.dev/docs/kit/types#app.d.ts
declare global {
	namespace App {
		interface PageData {
			/** Page title for <title> and the share picker. */
			title: string;
			/** Header and footer wordmark; a locale's layout overrides the canonical one. */
			brand: { name: string; tagline: string };
			/** Locale code under /locales/<code>/, or null on locale-agnostic routes. */
			locale: string | null;
			/** This page's .locale-peer-id, for "this page, in locale X". */
			peer?: string;
		}
	}
}

export {};
