import { readdir, readFile, stat } from 'node:fs/promises';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import config from '../astro.config.mjs';

const root = fileURLToPath(new URL('../dist/', import.meta.url));
const site = new URL(config.base, config.site);

async function exists(path) {
  try {
    return (await stat(path)).isFile();
  } catch (error) {
    if (error.code === 'ENOENT' || error.code === 'ENOTDIR') return false;
    throw error;
  }
}

const pages = (await readdir(root, { recursive: true })).filter(path => path.endsWith('.html'));
if (pages.length === 0) throw new Error('No compiled documentation pages. Run the build first.');

const broken = [];
for (const path of pages) {
  const html = await readFile(join(root, path), 'utf8');
  const page = new URL(path.replaceAll('\\', '/'), site);
  for (const [, href] of html.matchAll(/<(?:a|link)\b[^>]*\bhref="([^"]+)"/g)) {
    const url = new URL(href, page);
    if (url.origin !== site.origin) continue;
    if (!url.pathname.startsWith(site.pathname)) {
      broken.push(`${path} links outside the site base: ${href}`);
      continue;
    }
    const target = join(root, decodeURIComponent(url.pathname.slice(site.pathname.length)));
    if (!(await exists(target)) && !(await exists(join(target, 'index.html')))) {
      broken.push(`${path} links to a missing file: ${href}`);
    }
  }
}

if (broken.length) throw new Error(broken.join('\n'));
console.log(`Checked internal links on ${pages.length} pages under ${site.pathname}`);
