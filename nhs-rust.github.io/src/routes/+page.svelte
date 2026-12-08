<script lang="ts">
	import {
		Hero,
		HeroHeadline,
		ActionLink,
		Tag,
		TagGroup,
		Alert,
		DataTable,
		DataTableHead,
		DataTableBody,
		DataTableRow,
		DataTableTH,
		DataTableTD
	} from '@lilydesignsystem/svelte-headless';
	import { crates } from '#lib/crates.js';
	import { defaultLocale, localeCodes, homePath } from '#lib/content.js';
	import { homeOrder, isWorld, localeLabel, bcp47, dirOf } from '#lib/locales.js';

	const codes = localeCodes();
	const world = codes.filter(isWorld);
	const ordered = homeOrder(codes, defaultLocale);
	const endonym = (code: string) => localeLabel(code).split('(')[0].trim();

	const quickStart = `let release = nhs_dmd::Release::from_dir("path/to/unzipped/release")?;
for vmp in &release.vmp.vmps.items {
    println!("{} {}", vmp.id, vmp.name);
}`;
</script>

<svelte:head>
	<meta
		name="description"
		content="Rust crates for United Kingdom (UK) National Health Service (NHS) data and standards, including nhs-dmd for the NHS Dictionary of Medicines and Devices (dm+d)."
	/>
</svelte:head>

<main id="content">
	<Hero>
		<div class="container">
			<HeroHeadline label="nhs-rust">
				{#snippet media()}
					<TagGroup label="Project tags">
						<Tag label="Language">Rust</Tag>
						<Tag label="Domain">UK NHS data and standards</Tag>
						<Tag label="License">Open source, your choice of five licenses</Tag>
					</TagGroup>
				{/snippet}
				<h1>UK NHS crates for Rust</h1>
				<p class="subheadline">Typed, tested Rust for United Kingdom National Health Service data and standards.</p>
				<p>
					nhs-rust is a Rust workspace for working with UK National Health Service (NHS) data. Its first
					crate, <code>nhs-dmd</code>, parses the weekly XML release of the NHS Dictionary of Medicines and
					Devices (dm+d): every virtual and actual medicinal product and pack, with ingredients, lookups,
					prices, GTINs, and the supplementary BNF/ATC, history, and Trade Family files.
				</p>
				<p class="translations">
					Translations:
					{#each world as code, i (code)}<a href={homePath(code)} lang={bcp47(code)} dir={dirOf(code)}>{endonym(code)}</a
						>{i < world.length - 1 ? ', ' : ''}{/each}
				</p>
				<div class="cta-row">
					<ActionLink href="https://github.com/nhs-rust/nhs-rust">View on GitHub</ActionLink>
					<ActionLink class="secondary" href="https://docs.rs/nhs-dmd">Read the nhs-dmd docs</ActionLink>
				</div>
			</HeroHeadline>
		</div>
	</Hero>

	<section aria-labelledby="data-note-heading">
		<div class="container">
			<h2 id="data-note-heading" class="visually-hidden">Data note</h2>
			<Alert type="warning" heading="Data note">
				<p>
					This repository contains <strong>code only</strong>. dm+d data is distributed by NHS TRUD under
					its own licence; download it from TRUD yourself. Never commit release files here.
				</p>
			</Alert>
		</div>
	</section>

	<section aria-labelledby="crates-heading">
		<div class="container">
			<h2 id="crates-heading">Crates</h2>
			<div class="table-scroll">
				<DataTable label="Crates in the nhs-rust workspace">
					<DataTableHead>
						<DataTableRow>
							<DataTableTH scope="col">Crate</DataTableTH>
							<DataTableTH scope="col">Purpose</DataTableTH>
						</DataTableRow>
					</DataTableHead>
					<DataTableBody>
						{#each crates as crate (crate.name)}
							<DataTableRow>
								<DataTableTD>
									<a href={`https://crates.io/crates/${crate.name}`}><code>{crate.name}</code></a>
								</DataTableTD>
								<DataTableTD>{crate.purpose}</DataTableTD>
							</DataTableRow>
						{/each}
					</DataTableBody>
				</DataTable>
			</div>
		</div>
	</section>

	<section aria-labelledby="quick-start-heading">
		<div class="container">
			<h2 id="quick-start-heading">Quick start</h2>
			<pre class="code-block" role="region" aria-label="Rust quick start example"><code>{quickStart}</code></pre>
		</div>
	</section>

	<section aria-labelledby="locales-heading">
		<div class="container">
			<h2 id="locales-heading">Languages</h2>
			<ul class="locale-list">
				{#each ordered as code (code)}
					<li><a href={homePath(code)} lang={bcp47(code)} dir={dirOf(code)}>{localeLabel(code)}</a></li>
				{/each}
			</ul>
		</div>
	</section>
</main>

<style>
	.visually-hidden {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip: rect(0 0 0 0);
		white-space: nowrap;
	}
</style>
