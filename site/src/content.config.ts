import { defineCollection, z } from 'astro:content';
import { glob } from 'astro/loaders';

const guides = defineCollection({
  loader: glob({ base: '../docs/guides', pattern: '*.md' }),
  schema: z.object({ title: z.string(), description: z.string() }),
});

export const collections = { guides };
