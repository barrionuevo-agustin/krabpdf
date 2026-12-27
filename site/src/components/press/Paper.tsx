import { AnimatePresence, motion, useReducedMotion } from 'framer-motion';
import { useEffect, useMemo, useRef, useState } from 'react';
import invoiceFont from '@fontsource-variable/source-serif-4/files/source-serif-4-latin-wght-normal.woff2?inline';
import reportFont from '@fontsource-variable/ibm-plex-sans/files/ibm-plex-sans-latin-wght-normal.woff2?inline';
import labelFont from '@fontsource/barlow-condensed/files/barlow-condensed-latin-600-normal.woff2?inline';
import monoFont from '@fontsource-variable/jetbrains-mono/files/jetbrains-mono-latin-wght-normal.woff2?inline';
import type { PrintDocument } from './specimens';
import { textFor } from '../../i18n';

const a4Width = 210 * 96 / 25.4;
const paperFonts = {
  'Source Serif 4': { url: invoiceFont, weights: '200 900' },
  'IBM Plex Sans': { url: reportFont, weights: '100 700' },
  'Barlow Condensed': { url: labelFont, weights: '600' },
} satisfies Record<PrintDocument['font'], { url: string; weights: string }>;

interface PaperProps {
  document: PrintDocument;
  title: string;
  zoom?: 1 | 4;
  scan?: number;
  marks?: boolean;
}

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

export default function Paper({ document, title, zoom = 1, scan = 0, marks = false }: PaperProps) {
  const viewport = useRef<HTMLDivElement>(null);
  const [width, setWidth] = useState(280);
  const reduceMotion = useReducedMotion();
  const source = useMemo(() => previewDocument(document), [document]);

  useEffect(() => {
    const element = viewport.current;
    if (!element) return;
    const observer = new ResizeObserver(([entry]) => setWidth(entry.contentRect.width));
    observer.observe(element);
    return () => observer.disconnect();
  }, []);

  useEffect(() => {
    const element = viewport.current;
    if (!element) return;
    element.scrollTo({
      left: zoom === 4 ? element.clientWidth * .22 : 0,
      top: zoom === 4 ? element.clientHeight * .56 : 0,
    });
  }, [zoom]);

  return (
    <div className={`a4-paper${marks ? ' a4-marked' : ''}`}>
      {marks && <div aria-hidden="true">
        <span className="paper-mark top-left" /><span className="paper-mark top-right" />
        <span className="paper-mark bottom-left" /><span className="paper-mark bottom-right" />
        <span className="paper-ruler ruler-x" /><span className="paper-ruler ruler-y" />
        <span className="paper-length length-x">210 mm</span><span className="paper-length length-y">297 mm</span>
      </div>}
      <div ref={viewport} className="paper-viewport" data-zoom={zoom} tabIndex={zoom === 4 ? 0 : undefined}
        role={zoom === 4 ? 'region' : undefined} aria-label={zoom === 4 ? textFor(document.locale)('Detalle al 400 %, desplázate para inspeccionar la hoja', '400% detail, scroll to inspect the page') : undefined}>
        <div className="paper-surface" style={{ width: `${zoom * 100}%` }}>
          <iframe title={title} srcDoc={source} sandbox="" tabIndex={-1}
            style={{ transform: `scale(${width * zoom / a4Width})` }} />
        </div>
      </div>
      <AnimatePresence>
        {scan > 0 && !reduceMotion && <motion.span key={scan} className="paper-scan" aria-hidden="true"
          initial={{ top: '0%', opacity: 0 }} animate={{ top: '100%', opacity: [0, 1, 1, 0] }}
          exit={{ opacity: 0, transition: { duration: .1 } }} transition={{ duration: .55, ease: 'easeOut' }} />}
      </AnimatePresence>
    </div>
  );
}
