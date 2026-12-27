import { defineCollection, z } from 'astro:content';
import { glob } from 'astro/loaders';

const guideSchema = z.object({ title: z.string(), description: z.string() });
const guides = defineCollection({ loader: glob({ base: '../docs/guides', pattern: '*.md' }), schema: guideSchema });
const guidesEn = defineCollection({ loader: glob({ base: '../docs/guides/en', pattern: '*.md' }), schema: guideSchema });

export const collections = { guides, guidesEn };
