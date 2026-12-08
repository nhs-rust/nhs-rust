import { sitemap } from '#lib/sitemap.js';
import { localeCodes, localePaths } from '#lib/content.js';

export const prerender = true;

export const GET = () => sitemap(['/', ...localeCodes().flatMap(localePaths)]);
