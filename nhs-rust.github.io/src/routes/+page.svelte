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
	import { homeSchema, jsonLdScript } from '#lib/schema.js';

	const codes = localeCodes();
	const world = codes.filter(isWorld);
	const ordered = homeOrder(codes, defaultLocale);
	const endonym = (code: string) => localeLabel(code).split('(')[0].trim();

	const quickStart = `let client = nhs_trud::Client::new(std::env::var("TRUD_API_KEY")?);
let release = client.latest_release(nhs_trud::items::DMD)?;
let dmd_dir = client.download_and_unzip(&release, "downloads")?;
let dmd = nhs_dmd::Release::from_dir(&dmd_dir)?;

let mut ods = nhs_ods::Directory::new();
ods.extend(nhs_ods::read_gp_practices(std::fs::File::open("epraccur.csv")?)?);
let epd = nhs_epd::Reader::from_path("epd_snomed_202609.csv")?;`;
</script>

<svelte:head>
	<meta
		name="description"
		content="Rust crates for National Health Service (NHS) data in England: ODS organisation lookups, the dm+d medicines dictionary, TRUD reference downloads, and the English Prescribing Dataset."
	/>
	{@html jsonLdScript(homeSchema())}
</svelte:head>

<main id="content" tabindex="-1">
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
					nhs-rust is a Rust workspace for working with NHS England data: <code>nhs-ods</code> looks up
					ODS organisation codes offline, <code>nhs-dmd</code> parses the weekly dm+d medicines and
					devices XML release, <code>nhs-trud</code> downloads and verifies TRUD reference archives, and
					<code>nhs-epd</code> streams monthly English Prescribing Dataset CSVs with exact decimals,
					plus <code>nhs-core</code> for shared types, <code>nhs-fake</code> for fake data,
					<code>nhs-cli</code> for the command line, and the <code>nhs</code> crate that wraps them all behind feature flags.
				</p>
				<p class="translations">
					Translations:
					{#each world as code, i (code)}<a href={homePath(code)} lang={bcp47(code)} dir={dirOf(code)}>{endonym(code)}</a
						>{i < world.length - 1 ? ', ' : ''}{/each}
				</p>
				<div class="cta-row">
					<ActionLink href="https://github.com/nhs-rust/nhs-rust">View on GitHub</ActionLink>
					<ActionLink class="secondary" href="/locales/en-001/">Read the documentation</ActionLink>
				</div>
			</HeroHeadline>
		</div>
	</Hero>

	<section aria-labelledby="data-note-heading">
		<div class="container">
			<h2 id="data-note-heading" class="visually-hidden">Data note</h2>
			<Alert type="warning" heading="Data note">
				<p>
					This repository contains <strong>code only</strong> and no NHS data. Download ODS exports from NHS
					England Digital (Open Government Licence v3.0), dm+d from NHS TRUD (under its licence), and EPD
					from the NHSBSA Open Data Portal (Open Government Licence v3.0). Never commit downloaded data or
					API keys here.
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
