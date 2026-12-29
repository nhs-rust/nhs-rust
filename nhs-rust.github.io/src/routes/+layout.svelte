<script lang="ts">
	import favicon from '#lib/assets/favicon.svg';
	import '#lib/theme.css';
	import { SkipLink, Header, Footer, NavigationMenu } from '@lilydesignsystem/svelte-headless';
	import PickerBar from '@lilydesignsystem/svelte-picker-bar';
	import { page } from '$app/state';
	import { onDestroy } from 'svelte';
	import { afterNavigate, goto } from '$app/navigation';
	import { shareTargets } from '#lib/share-targets.js';
	import { ui } from '#lib/i18n.js';
	import { LOCALE_LABELS } from '#lib/locales.js';
	import { alternates, defaultLocale, localeCodes, peerPath, homePath } from '#lib/content.js';
	import { pageUrl } from '#lib/schema.js';

	let { children } = $props();

	const year = new Date().getFullYear();
	const codes = localeCodes();

	const t = $derived(ui(page.data.locale));
	const homeHref = $derived(page.data.locale ? homePath(page.data.locale) : '/');
	const canonical = $derived(page.data.locale ? peerPath(page.data.locale, page.data.peer) : '/');

	// Only add tab stops where the arrow keys are needed to read hidden content.
	// Recheck rendered Markdown after navigation and when the text size changes.
	let scrollers: ResizeObserver | undefined;
	afterNavigate(() => {
		scrollers?.disconnect();
		const observer = new ResizeObserver((entries) => {
			for (const { target } of entries) {
				if (target.scrollWidth > target.clientWidth) target.setAttribute('tabindex', '0');
				else target.removeAttribute('tabindex');
			}
		});
		scrollers = observer;
		for (const element of document.querySelectorAll('main pre, .prose table, .table-scroll')) {
			observer.observe(element);
		}
	});
	onDestroy(() => scrollers?.disconnect());

	// Choosing a locale goes to "this page, in that locale" via the peer id.
	// The picker also reports its initial value on mount; ignore that, or the
	// locale-agnostic root page would redirect itself to the default locale.
	function changeLocale(code: string) {
		if (code === (page.data.locale ?? defaultLocale)) return;
		const target = peerPath(code, page.data.peer);
		if (target !== page.url.pathname) goto(target);
	}
</script>

<svelte:head>
	<link rel="icon" href={favicon} />
	<title>{page.data.title}</title>
	{#if !page.error}
		<link rel="canonical" href={pageUrl(canonical)} />
		{#each alternates(page.data.peer) as { hreflang, path } (hreflang)}
			<link rel="alternate" {hreflang} href={pageUrl(path)} />
		{/each}
	{/if}
</svelte:head>

<SkipLink href="#content" label={t.skipToContent} />

<Header label={page.data.brand.name}>
	<div class="container">
		<a class="brand" href={homeHref}>
			{page.data.brand.name} <small>{page.data.brand.tagline}</small>
		</a>
		<div class="header-right">
			<NavigationMenu label={t.nav.label}>
				<a href={homeHref}>{t.nav.home}</a>
				<a href="/#crates-heading">{t.nav.crates}</a>
				<a href="/#locales-heading">{t.nav.locales}</a>
				<a href="https://github.com/nhs-rust/nhs-rust">{t.nav.github}</a>
			</NavigationMenu>
			<PickerBar
				class="header-utilities"
				messages={{
					theme: t.pickers.theme,
					locale: t.pickers.locale,
					textSize: t.pickers.textSize,
					share: t.pickers.share
				}}
				themesUrl="/themes"
				themes={['light', 'dark']}
				themeProps={{ detectFromSystem: true, storageKey: 'nhs-rust-theme', themeLabels: t.pickers.themes }}
				locales={codes}
				localeProps={{
					value: page.data.locale ?? defaultLocale,
					localeLabels: LOCALE_LABELS,
					onChange: changeLocale
				}}
				textSizeProps={{ storageKey: 'nhs-rust-text-size', sizeLabels: t.pickers.sizes }}
				shareTargets={shareTargets}
				shareProps={{
					url: page.url.href,
					title: page.data.title,
					copyLabel: t.pickers.copyLink,
					copiedLabel: t.pickers.linkCopied,
					copyFailedLabel: t.pickers.copyFailed
				}}
			/>
		</div>
	</div>
</Header>

{@render children()}

<Footer label={t.footer.label}>
	<div class="container">
		<p>
			© {year}
			<a href="https://github.com/nhs-rust">nhs-rust</a>
			· {t.footer.codeLicensed}
			<a href="https://github.com/nhs-rust/nhs-rust/blob/main/nhs-rust.github.io/LICENSE">Apache-2.0</a>
			· {t.footer.builtWith}
			<a href="https://svelte.dev">SvelteKit</a>
			{t.footer.and}
			<a href="https://lilydesignsystem.github.io/">{t.footer.designSystem}</a>
			· <a href={page.data.locale ? `/locales/${page.data.locale}/sitemap.xml` : '/sitemap.xml'}>{t.sitemap}</a>
		</p>
		<p>{t.footer.disclaimer}</p>
	</div>
</Footer>
