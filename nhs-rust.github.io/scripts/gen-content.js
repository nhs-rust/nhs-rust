// Generate the site's data from the nhs-rust monorepo:
//
//   src/lib/generated/crates.json          from the Cargo manifests
//   src/lib/generated/locales-index.json   lightweight routing/navigation index
//   src/lib/generated/locales/<code>.json  per-locale content (markdown rendered to HTML)
//   static/search/index.json               manifest of per-locale search indexes
//   static/search/<code>.json              per-locale plain-text search index
//   static/llms.txt, static/llms.json      synced from the monorepo root
//
//   node scripts/gen-content.js [path-to-nhs-rust]   (default: .., else .monorepo)
//
// This directory is a git subtree of the monorepo. Locally the monorepo is the
// parent directory. In CI the pages repo holds only this directory, so the
// deploy workflow checks the public monorepo out into .monorepo first.

import {
	copyFileSync,
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	rmSync,
	writeFileSync
} from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { marked } from 'marked';

const siteRoot = join(dirname(fileURLToPath(import.meta.url)), '..');
const defaultRoot = existsSync(join(siteRoot, '..', 'Cargo.toml'))
	? join(siteRoot, '..')
	: join(siteRoot, '.monorepo');
const root = process.argv[2] ?? defaultRoot;
const outDir = join(siteRoot, 'src/lib/generated');

// ---------- crates ----------

/** Return the body of `[section]` up to the next top-level table header. */
function section(toml, name) {
	const start = toml.search(new RegExp(`^\\[${name}\\]\\s*$`, 'm'));
	if (start === -1) return '';
	const rest = toml.slice(start).replace(/^\[.*?\]\s*?\n/, '');
	const end = rest.search(/^\[/m);
	return end === -1 ? rest : rest.slice(0, end);
}

/** Read a `key = "value"` string from a TOML fragment. */
function str(fragment, key) {
	const m = fragment.match(new RegExp(`^\\s*${key}\\s*=\\s*"((?:[^"\\\\]|\\\\.)*)"`, 'm'));
	return m ? m[1].replace(/\\"/g, '"') : null;
}

function crate(path) {
	const manifest = readFileSync(join(root, path, 'Cargo.toml'), 'utf8');
	const pkg = section(manifest, 'package');
	const name = str(pkg, 'name');
	const purpose = str(pkg, 'description');
	if (!name) throw new Error(`${path || '.'}/Cargo.toml has no [package] name`);
	if (!purpose) throw new Error(`${path || '.'}/Cargo.toml has no [package] description`);
	return { name, path, purpose };
}

const workspace = readFileSync(join(root, 'Cargo.toml'), 'utf8');
const membersBlock = section(workspace, 'workspace').match(/members\s*=\s*\[([\s\S]*?)\]/);
const members = membersBlock ? [...membersBlock[1].matchAll(/"([^"]+)"/g)].map((m) => m[1]) : [];
const crates = [...(section(workspace, 'package') ? [crate('')] : []), ...members.map(crate)];

// ---------- locales ----------

const DEFAULT_LOCALE = 'en-us';
const localesDir = join(root, 'locales');

const peerOf = (dir) => {
	const id = readFileSync(join(dir, '.locale-peer-id'), 'utf8');
	if (!/^[0-9a-f]{32}\n$/.test(id)) throw new Error(`bad .locale-peer-id in ${dir}`);
	return id.trim();
};

const inline = (text) => marked.parseInline(text);
const html = (tokens) => marked.parser(tokens);

/** Split a home page into hero parts: h1, then subheadline, intro, and translations paragraphs. */
function home(dir) {
	const tokens = marked.lexer(readFileSync(join(dir, 'index.md'), 'utf8'));
	const body = tokens.filter((t) => t.type !== 'space');
	const h1 = body.findIndex((t) => t.type === 'heading' && t.depth === 1);
	const firstH2 = body.findIndex((t) => t.type === 'heading' && t.depth === 2);
	const hero = body.slice(h1 + 1, firstH2 === -1 ? body.length : firstH2);
	const paras = hero.filter((t) => t.type === 'paragraph');
	if (paras.length !== 3) {
		throw new Error(`${dir}/index.md needs a subheadline, introduction and translations before the first section`);
	}
	const rest = firstH2 === -1 ? [] : body.slice(firstH2);
	rest.links = tokens.links;
	return {
		peer: peerOf(dir),
		title: body[h1]?.text ?? '',
		subheadline: inline(paras[0].text),
		intro: inline(paras[1].text),
		// Each language name should be pronounced in its own language.
		translations: inline(paras[2].text).replace(
			/<a href="\.\.\/([a-z]{2}-001)\/">/g,
			'<a href="../$1/" lang="$1" dir="auto">'
		),
		bodyHtml: html(rest)
	};
}

/** A topic: its h1 title, and the rest rendered. */
function topic(dir, slug) {
	const tokens = marked.lexer(readFileSync(join(dir, 'index.md'), 'utf8'));
	const h1 = tokens.findIndex((t) => t.type === 'heading' && t.depth === 1);
	const title = h1 === -1 ? slug : tokens[h1].text;
	const rest = tokens.filter((_, i) => i !== h1);
	rest.links = tokens.links;
	return { slug, peer: peerOf(dir), title, bodyHtml: html(rest) };
}

const codes = existsSync(localesDir)
	? readdirSync(localesDir, { withFileTypes: true }).filter((d) => d.isDirectory()).map((d) => d.name).sort()
	: [];

const locales = codes.map((code) => {
	const dir = join(localesDir, code);
	const topicsDir = join(dir, 'topics');
	const topics = existsSync(topicsDir)
		? readdirSync(topicsDir, { withFileTypes: true })
				.filter((d) => d.isDirectory())
				.map((d) => topic(join(topicsDir, d.name), d.name))
		: [];
	return { code, home: home(dir), topics };
});

// Order topics the same in every locale: by where the default locale's home page links them.
const canonical = locales.find((l) => l.code === DEFAULT_LOCALE) ?? locales[0];
if (canonical) {
	const homeMd = readFileSync(join(localesDir, canonical.code, 'index.md'), 'utf8');
	const rank = new Map(
		[...canonical.topics]
			.map((t) => [t.peer, homeMd.indexOf(`topics/${t.slug}/`)])
			.map(([peer, i]) => [peer, i === -1 ? Infinity : i])
	);
	for (const l of locales) {
		l.topics.sort((a, b) => (rank.get(a.peer) ?? Infinity) - (rank.get(b.peer) ?? Infinity) || a.slug.localeCompare(b.slug));
	}
}

const decodeEntities = (s) =>
	s
		.replace(/&lt;/g, '<')
		.replace(/&gt;/g, '>')
		.replace(/&quot;/g, '"')
		.replace(/&#39;/g, "'")
		// Last, so an escaped entity such as &amp;lt; is decoded only once.
		.replace(/&amp;/g, '&');

const plainText = (htmlStr) =>
	decodeEntities(htmlStr.replace(/<pre[\s\S]*?<\/pre>/gi, ' ').replace(/<[^>]+>/g, ' '))
		.replace(/\s+/g, ' ')
		.trim();

const extractHeadings = (htmlStr) =>
	[...htmlStr.matchAll(/<h[23][^>]*>([\s\S]*?)<\/h[23]>/gi)]
		.map((m) => decodeEntities(m[1].replace(/<[^>]+>/g, ' ')).replace(/\s+/g, ' ').trim())
		.filter(Boolean);

const localesOutDir = join(outDir, 'locales');
const searchOutDir = join(siteRoot, 'static/search');

rmSync(join(outDir, 'content.json'), { force: true });
rmSync(localesOutDir, { recursive: true, force: true });
rmSync(searchOutDir, { recursive: true, force: true });

mkdirSync(localesOutDir, { recursive: true });
mkdirSync(searchOutDir, { recursive: true });

writeFileSync(join(outDir, 'crates.json'), JSON.stringify(crates, null, '\t') + '\n');

const localesIndex = {
	defaultLocale: DEFAULT_LOCALE,
	locales: locales.map((l) => ({
		code: l.code,
		home: {
			peer: l.home.peer,
			title: l.home.title,
			subheadline: l.home.subheadline
		},
		topics: l.topics.map((t) => ({
			slug: t.slug,
			peer: t.peer,
			title: t.title
		}))
	}))
};
writeFileSync(join(outDir, 'locales-index.json'), JSON.stringify(localesIndex, null, '\t') + '\n');

for (const l of locales) {
	writeFileSync(join(localesOutDir, `${l.code}.json`), JSON.stringify(l, null, '\t') + '\n');

	const entries = [
		{
			url: `/locales/${l.code}/`,
			title: l.home.title,
			headings: extractHeadings(l.home.bodyHtml),
			text: plainText(`${l.home.subheadline} ${l.home.intro} ${l.home.bodyHtml}`)
		},
		...l.topics.map((t) => ({
			url: `/locales/${l.code}/topics/${t.slug}/`,
			title: t.title,
			headings: extractHeadings(t.bodyHtml),
			text: plainText(t.bodyHtml)
		}))
	];
	writeFileSync(
		join(searchOutDir, `${l.code}.json`),
		JSON.stringify({ locale: l.code, entries }, null, '\t') + '\n'
	);
}

const searchIndex = {
	defaultLocale: DEFAULT_LOCALE,
	locales: locales.map((l) => ({
		code: l.code,
		url: `/search/${l.code}.json`,
		entries: 1 + l.topics.length
	}))
};
writeFileSync(join(searchOutDir, 'index.json'), JSON.stringify(searchIndex, null, '\t') + '\n');

for (const name of ['llms.txt', 'llms.json']) {
	const src = join(root, name);
	if (existsSync(src)) {
		copyFileSync(src, join(siteRoot, 'static', name));
	}
}

console.log(
	`wrote ${crates.length} crates, ${locales.length} split locales, and ${locales.length} search indexes to ${outDir} and ${searchOutDir}`
);
