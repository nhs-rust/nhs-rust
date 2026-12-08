<script lang="ts">
	import { Hero, HeroHeadline } from '@lilydesignsystem/svelte-headless';

	let { data } = $props();
</script>

<main id="content">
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
