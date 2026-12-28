import { defineConfig } from 'astro/config';
import react from '@astrojs/react';

const base = '/krabpdf/';
const englishGuideSlugs = ['getting-started', 'cli', 'compatibility', 'dotnet', 'benchmarks', 'server'];
const previousEnglishBenchmarks = ['alpha2-benchmarks', 'linux-benchmarks', 'linux-profiling', 'linux-invoice'];
const previousSpanishBenchmarks = ['rendimiento-alpha2', 'rendimiento-linux', 'perfil-linux', 'factura-linux'];

export default defineConfig({
  site: 'https://barrionuevo-agustin.github.io',
  base,
  trailingSlash: 'always',
  output: 'static',
  integrations: [react()],
  markdown: { shikiConfig: { theme: 'github-light' } },
  redirects: {
    '/en': base,
    ...Object.fromEntries(englishGuideSlugs.map(slug => [`/en/docs/${slug}`, `${base}docs/${slug}/`])),
    '/docs/rendimiento': `${base}es/docs/rendimiento/`,
    ...Object.fromEntries(previousEnglishBenchmarks.flatMap(slug => [
      [`/docs/${slug}`, `${base}docs/benchmarks/`],
      [`/en/docs/${slug}`, `${base}docs/benchmarks/`],
    ])),
    ...Object.fromEntries(previousSpanishBenchmarks.flatMap(slug => [
      [`/docs/${slug}`, `${base}es/docs/rendimiento/`],
      [`/es/docs/${slug}`, `${base}es/docs/rendimiento/`],
    ])),
  },
});
