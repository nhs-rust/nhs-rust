import { crates } from './crates.js';
import { homePath, localeCodes, topicPath } from './content.js';
import { bcp47 } from './locales.js';

const ORIGIN = 'https://nhs-rust.github.io';
const REPO = 'https://github.com/nhs-rust/nhs-rust';
const LICENSES = [
	'https://opensource.org/license/mit',
	'https://www.apache.org/licenses/LICENSE-2.0',
	'https://www.gnu.org/licenses/old-licenses/gpl-2.0.html',
	'https://www.gnu.org/licenses/gpl-3.0.html',
	'https://opensource.org/license/bsd-3-clause'
];

/** Rendered markdown as plain text, for attributes and JSON-LD. */
export const plainText = (html: string) =>
	html
		.replace(/<[^>]*>/g, '')
		.replace(/&lt;/g, '<')
		.replace(/&gt;/g, '>')
		.replace(/&quot;/g, '"')
		.replace(/&#39;/g, "'")
		// Last, so an escaped entity such as &amp;lt; is decoded only once.
		.replace(/&amp;/g, '&')
		.replace(/\s+/g, ' ')
		.trim();

/** Absolute URL of a site path, with each segment (native-script slugs) encoded. */
export const pageUrl = (path: string) => ORIGIN + path.split('/').map(encodeURIComponent).join('/');

/** Serialize a Schema.org JSON-LD object safely for `<svelte:head>` `{@html ...}`. */
export function jsonLdScript(schema: Record<string, unknown>): string {
	const json = JSON.stringify(schema).replace(/</g, '\\u003c');
	return `<script type="application/ld+json">${json}</script>`;
}

export function homeSchema(): Record<string, unknown> {
	return {
		'@context': 'https://schema.org',
		'@graph': [
			{
				'@type': 'Organization',
				'@id': `${ORIGIN}/#organization`,
				name: 'nhs-rust',
				url: `${ORIGIN}/`,
				sameAs: ['https://github.com/nhs-rust', REPO],
				description:
					'Independent open-source Rust project for UK NHS data and standards. Not affiliated with or endorsed by the NHS, NHS England, or NHSBSA.'
			},
			{
				'@type': 'WebSite',
				'@id': `${ORIGIN}/#website`,
				url: `${ORIGIN}/`,
				name: 'nhs-rust',
				inLanguage: localeCodes().map(bcp47),
				publisher: { '@id': `${ORIGIN}/#organization` }
			},
			{
				'@type': 'SoftwareSourceCode',
				'@id': `${ORIGIN}/#software`,
				name: 'nhs-rust',
				url: `${ORIGIN}/`,
				codeRepository: REPO,
				programmingLanguage: 'Rust',
				runtimePlatform: 'Rust 1.99+ (Edition 2024)',
				license: LICENSES,
				author: { '@id': `${ORIGIN}/#organization` },
				hasPart: crates.map((c) => ({
					'@type': 'SoftwareSourceCode',
					name: c.name,
					description: c.purpose,
					url: `https://crates.io/crates/${c.name}`,
					codeRepository: c.path ? `${REPO}/tree/main/${c.path}` : REPO,
					programmingLanguage: 'Rust',
					license: LICENSES
				}))
			},
			{
				'@type': 'FAQPage',
				'@id': `${ORIGIN}/#faq`,
				mainEntity: [
					{
						'@type': 'Question',
						name: 'What Rust crates are in the nhs-rust workspace?',
						acceptedAnswer: {
							'@type': 'Answer',
							text: 'The workspace contains nine crates: nhs (a thin wrapper that re-exports the others behind feature flags), nhs-core (shared types such as ODS codes, NHS numbers, and the four UK health services), nhs-ods (offline ODS organisation lookups), nhs-dmd (dm+d weekly XML release parser and hash index), nhs-trud (TRUD API client with SHA-256 verification, optional PGP verification, and archive extraction), nhs-epd (streaming English Prescribing Dataset CSV reader with exact decimals), nhs-wpd (streaming NWSSP NHS Wales Monthly GP Prescribing Data Extract reader with exact decimals), nhs-fake (deterministic fake data for tests), and nhs-cli (the nhs command: nhs fake generates fake data, and nhs ods looks up ODS codes).'
						}
					},
					{
						'@type': 'Question',
						name: 'Does nhs-rust contain NHS data or TRUD API keys?',
						acceptedAnswer: {
							'@type': 'Answer',
							text: 'No. This repository contains code only and synthetic test fixtures. Download ODS CSV exports from NHS England Digital under the Open Government Licence v3.0, dm+d from NHS TRUD (item 24) under its licence, and EPD from the NHSBSA Open Data Portal under the Open Government Licence v3.0.'
						}
					},
					{
						'@type': 'Question',
						name: 'Which UK health services do these crates cover?',
						acceptedAnswer: {
							'@type': 'Answer',
							text: 'Health is devolved across the four UK nations: NHS England (England), NHS Wales (Wales), NHS Scotland (Scotland), and Health and Social Care in Northern Ireland (Northern Ireland, which is named Health and Social Care in Northern Ireland rather than NHS Northern Ireland). nhs-core models all four via HealthService. The crates focus on NHS England data, and also support the UK-wide dm+d dictionary, NHS Wales local health boards and sites (wlhb.csv, wlhbsite.csv), shared England-and-Wales dispensaries (edispensary.csv), NWSSP NHS Wales Monthly GP Prescribing extracts (nhs-wpd), and NHS Scotland health board and GP practice records from ORD XML or FHIR R4 JSON.'
						}
					},
					{
						'@type': 'Question',
						name: 'What license and Minimum Supported Rust Version (MSRV) does nhs-rust use?',
						acceptedAnswer: {
							'@type': 'Answer',
							text: 'The workspace is multi-licensed under MIT OR Apache-2.0 OR GPL-2.0 OR GPL-3.0 OR BSD-3-Clause, uses Rust Edition 2024, and sets MSRV to Rust 1.99.'
						}
					}
				]
			}
		]
	};
}

export function localeHomeSchema(
	localeCode: string,
	title: string,
	descriptionHtml: string
): Record<string, unknown> {
	return {
		'@context': 'https://schema.org',
		'@type': 'WebPage',
		url: pageUrl(homePath(localeCode)),
		name: title,
		description: plainText(descriptionHtml),
		inLanguage: bcp47(localeCode),
		isPartOf: { '@id': `${ORIGIN}/#website` },
		about: { '@id': `${ORIGIN}/#software` }
	};
}

export function topicSchema(
	localeCode: string,
	homeTitle: string,
	slug: string,
	topicTitle: string
): Record<string, unknown> {
	const home = pageUrl(homePath(localeCode));
	const url = pageUrl(topicPath(localeCode, slug));
	return {
		'@context': 'https://schema.org',
		'@graph': [
			{
				'@type': 'TechArticle',
				headline: topicTitle,
				url,
				inLanguage: bcp47(localeCode),
				isPartOf: { '@id': `${ORIGIN}/#website` },
				about: { '@id': `${ORIGIN}/#software` }
			},
			{
				'@type': 'BreadcrumbList',
				itemListElement: [
					{
						'@type': 'ListItem',
						position: 1,
						name: homeTitle,
						item: home
					},
					{
						'@type': 'ListItem',
						position: 2,
						name: topicTitle,
						item: url
					}
				]
			}
		]
	};
}
