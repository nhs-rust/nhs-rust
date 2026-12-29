<script lang="ts">
	import {
		BreadcrumbNav,
		BreadcrumbList,
		BreadcrumbListItem,
		BreadcrumbLink,
		PaginationNav,
		PaginationList,
		PaginationListItem,
		PaginationLink
	} from '@lilydesignsystem/svelte-headless';
	import { ui } from '#lib/i18n.js';
	import { homePath, topicPath } from '#lib/content.js';
	import { jsonLdScript, plainText, topicSchema } from '#lib/schema.js';

	let { data } = $props();
	const t = $derived(ui(data.locale));
	// The first paragraph says what the topic is.
	const description = $derived(plainText(data.topic.bodyHtml.match(/<p>([\s\S]*?)<\/p>/)?.[1] ?? data.topic.title));
</script>

<svelte:head>
	<meta name="description" content={description} />
	{@html jsonLdScript(topicSchema(data.locale!, data.home.title, data.topic.slug, data.topic.title))}
</svelte:head>

<main id="content" tabindex="-1">
	<section>
		<div class="container prose">
			<BreadcrumbNav label={t.breadcrumb}>
				<BreadcrumbList>
					<BreadcrumbListItem>
						<BreadcrumbLink href={homePath(data.locale!)}>{data.home.title}</BreadcrumbLink>
					</BreadcrumbListItem>
					<BreadcrumbListItem current>
						<span aria-current="page">{data.topic.title}</span>
					</BreadcrumbListItem>
				</BreadcrumbList>
			</BreadcrumbNav>

			<h1>{data.topic.title}</h1>
			<p class="topic-position">{t.topicPosition(data.position, data.total)}</p>

			{@html data.topic.bodyHtml}

			<PaginationNav label={t.pagination}>
				<PaginationList label={t.pagination}>
					{#if data.previous}
						<PaginationListItem>
							<PaginationLink href={topicPath(data.locale!, data.previous.slug)} rel="prev">
								{t.previous}: {data.previous.title}
							</PaginationLink>
						</PaginationListItem>
					{/if}
					{#if data.next}
						<PaginationListItem>
							<PaginationLink href={topicPath(data.locale!, data.next.slug)} rel="next">
								{t.next}: {data.next.title}
							</PaginationLink>
						</PaginationListItem>
					{/if}
				</PaginationList>
			</PaginationNav>
		</div>
	</section>
</main>
