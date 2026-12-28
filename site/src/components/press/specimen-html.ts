import invoiceFont from '@fontsource-variable/source-serif-4/files/source-serif-4-latin-wght-normal.woff2?inline';
import reportFont from '@fontsource-variable/ibm-plex-sans/files/ibm-plex-sans-latin-wght-normal.woff2?inline';
import labelFont from '@fontsource/barlow-condensed/files/barlow-condensed-latin-600-normal.woff2?inline';
import monoFont from '@fontsource-variable/jetbrains-mono/files/jetbrains-mono-latin-wght-normal.woff2?inline';
import type { APIRoute } from 'astro';
import type { Locale } from '../../i18n';
import { getSpecimens, type PrintDocument } from './specimens';

const paperFonts = {
  'Source Serif 4': { url: invoiceFont, weights: '200 900' },
  'IBM Plex Sans': { url: reportFont, weights: '100 700' },
  'Barlow Condensed': { url: labelFont, weights: '600' },
} satisfies Record<PrintDocument['font'], { url: string; weights: string }>;

export function previewDocument({ html, css, font, locale }: PrintDocument) {
  const styles = css.replace(/<\/style/gi, '\\3c /style');
  const { url, weights } = paperFonts[font];

  return `<!doctype html>
<html lang="${locale}"><head><meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'; font-src data:; img-src data:; form-action 'none'; base-uri 'none'">
<style>
  @font-face { font-family: '${font}'; src: url('${url}') format('woff2'); font-weight: ${weights}; }
  @font-face { font-family: 'JetBrains Mono'; src: url('${monoFont}') format('woff2'); font-weight: 100 800; }
  :root { --mono: 'JetBrains Mono', monospace; color-scheme: light; }
  *, *::before, *::after { box-sizing: border-box; }
  html, body { width: 210mm; min-height: 297mm; margin: 0; overflow: hidden; background: #f7f5f0; color: #141413; }
  body { font: 24px var(--mono); }
  ${styles}
</style></head><body>${html}</body></html>`;
}

export function specimenSourcePaths(locale: Locale) {
  return getSpecimens(locale).map(({ filename, document }) => ({
    params: { id: filename },
    props: { document },
  }));
}

export const serveSpecimenSource: APIRoute = ({ props }) => new Response(previewDocument(props.document), {
  headers: { 'Content-Type': 'text/html; charset=utf-8' },
});
