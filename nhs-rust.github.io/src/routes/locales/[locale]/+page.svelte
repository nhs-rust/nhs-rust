<script lang="ts">
	import { Hero, HeroHeadline } from '@lilydesignsystem/svelte-headless';
	import { jsonLdScript, localeHomeSchema, plainText } from '#lib/schema.js';

	let { data } = $props();
	const description = $derived(plainText(data.home.intro));
</script>

<svelte:head>
	<meta name="description" content={description} />
	{@html jsonLdScript(localeHomeSchema(data.locale!, data.home.title, data.home.intro))}
</svelte:head>

<main id="content" tabindex="-1">
	<Hero>
		<div class="container">
			<HeroHeadline label={data.home.title}>
				{#snippet media()}{/snippet}
				<h1>{data.home.title}</h1>
				<p class="subheadline">{@html data.home.subheadline}</p>
				<p>{@html data.home.intro}</p>
				<p class="translations">{@html data.home.translations}</p>
			</HeroHeadline>
		</div>
	</Hero>

	<section>
		<div class="container prose">
			{@html data.home.bodyHtml}
		</div>
	</section>
</main>
