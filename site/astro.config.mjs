import { defineConfig } from 'astro/config';
import react from '@astrojs/react';

const base = '/krabpdf/';
const englishGuideSlugs = ['cli', 'compatibility', 'dotnet', 'benchmarks', 'linux-benchmarks', 'linux-profiling', 'linux-invoice', 'server'];

export default defineConfig({
  site: 'https://barrionuevo-agustin.github.io',
  base,
  trailingSlash: 'always',
  output: 'static',
  integrations: [react()],
  redirects: {
    '/en': base,
    ...Object.fromEntries(englishGuideSlugs.map(slug => [`/en/docs/${slug}`, `${base}docs/${slug}/`])),
    '/docs/rendimiento': `${base}es/docs/rendimiento/`,
    '/docs/rendimiento-linux': `${base}es/docs/rendimiento-linux/`,
    '/docs/perfil-linux': `${base}es/docs/perfil-linux/`,
    '/docs/factura-linux': `${base}es/docs/factura-linux/`,
  },
});
