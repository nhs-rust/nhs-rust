// Locale labels for the picker and the home page's locale list, each in its own language.

export const LOCALE_LABELS: Record<string, string> = {
	'ar-001': 'العربية (العالم)',
	'ar-eg': 'العربية (مصر)',
	'cy-001': 'Cymraeg (Byd)',
	'cy-gb': 'Cymraeg (Y Deyrnas Unedig)',
	'en-001': 'English (World)',
	'en-gb': 'English (United Kingdom)',
	'en-us': 'English (United States)',
	'hi-001': 'हिन्दी (विश्व)',
	'hi-in': 'हिन्दी (भारत)',
	'zh-001': '中文 (世界)',
	'zh-cn': '中文 (中国)'
};

/** The locale's label, or its raw code when it has none yet. */
export const localeLabel = (code: string): string => LOCALE_LABELS[code] ?? code;

/** The language subtag: "cy-gb" → "cy". */
export const languageOf = (code: string): string => code.split('-')[0];

/** BCP 47 form for the lang attribute: "en-gb" → "en-GB", "en-001" → "en-001". */
export const bcp47 = (code: string): string => {
	const [lang, region] = code.split('-');
	return region ? `${lang}-${/^\d+$/.test(region) ? region : region.toUpperCase()}` : lang;
};

const RTL = new Set(['ar', 'fa', 'he', 'ur']);

/** Writing direction. */
export const dirOf = (code: string): 'ltr' | 'rtl' => (RTL.has(languageOf(code)) ? 'rtl' : 'ltr');

/** The -001 (World) variant? */
export const isWorld = (code: string): boolean => code.endsWith('-001');

/**
 * Order for the home page's locale list: the default locale first, then grouped
 * by language name (the label before "("), the -001 variant first within each
 * group, then by label. Alphabetical-by-label alone would not do this.
 */
export function homeOrder(codes: string[], defaultLocale: string): string[] {
	const name = (c: string) => localeLabel(c).split('(')[0].trim();
	return [...codes].sort((a, b) => {
		if (a === defaultLocale) return -1;
		if (b === defaultLocale) return 1;
		const byName = name(a).localeCompare(name(b));
		if (byName) return byName;
		if (isWorld(a) !== isWorld(b)) return isWorld(a) ? -1 : 1;
		return localeLabel(a).localeCompare(localeLabel(b));
	});
}
