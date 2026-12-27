import { useEffect, useRef, useState } from 'react';
import { gsap } from 'gsap';
import { ArrowUpRight } from 'lucide-react';
import { guidePath, textFor, type Locale } from '../../i18n';

type Mode = 'cold' | 'resident';
type Measurement = {
  preflight: { passes: boolean };
  pdfs_per_second?: number;
  p95_ms?: number;
  peak_rss_mib?: number;
};

export type BenchmarkReport = {
  documents: Record<string, Record<Locale, string>>;
  engines: Record<string, string>;
  versions: Record<string, string>;
  results: Record<Mode, Record<string, Record<string, Record<string, Measurement>>>>;
};

export default function BenchmarkTable({ data, locale }: { data: BenchmarkReport; locale: Locale }) {
  const text = textFor(locale);
  const [document, setDocument] = useState('factura');
  const [mode, setMode] = useState<Mode>('cold');
  const [workers, setWorkers] = useState('4');
  const table = useRef<HTMLTableElement>(null);
  const numbers = new Intl.NumberFormat(locale, { maximumFractionDigits: 2 });
  const rows = Object.entries(data.results[mode]).map(([engine, documents]) => ({
    engine,
    measurement: documents[document][workers],
  }));
  const maximum = Math.max(1, ...rows.map(({ measurement }) => measurement.pdfs_per_second ?? 0));

  useEffect(() => {
    const media = gsap.matchMedia();
    media.add('(prefers-reduced-motion: no-preference)', () => {
      gsap.fromTo(table.current?.querySelectorAll('[data-bench-bar]') ?? [],
        { scaleX: .25 }, { scaleX: 1, duration: .35, ease: 'power2.out' });
    });
    return () => media.revert();
  }, [document, mode, workers]);

  return (
    <div>
      <div className="bench-controls">
        <label>{text('Espécimen', 'Specimen')}
          <select value={document} onChange={event => setDocument(event.target.value)}>
            {Object.entries(data.documents).map(([id, title]) => <option key={id} value={id}>{title[locale]}</option>)}
          </select>
        </label>
        <label>{text('Modalidad', 'Mode')}
          <select value={mode} onChange={event => setMode(event.target.value as Mode)}>
            <option value="cold">{text('Proceso nuevo por PDF', 'New process per PDF')}</option>
            <option value="resident">{text('Proceso residente', 'Resident process')}</option>
          </select>
        </label>
        <label>{text('Conversiones simultáneas', 'Concurrent conversions')}
          <select value={workers} onChange={event => setWorkers(event.target.value)}>
            <option value="1">1</option>
            <option value="4">4</option>
          </select>
        </label>
      </div>
      <div className="bench-overflow" tabIndex={0} role="region" aria-label={text('Resultados del benchmark', 'Benchmark results')}>
        <table className="bench-table" ref={table} aria-label={data.documents[document][locale]}>
          <thead><tr>
            <th scope="col">{text('Motor', 'Engine')}</th>
            <th scope="col">PDF/s</th>
            <th scope="col">p95 <small>ms</small></th>
            <th scope="col">{text('RAM pico', 'Peak RAM')} <small>MiB</small></th>
          </tr></thead>
          <tbody>
            {rows.map(({ engine, measurement }) => (
              <tr key={engine} data-krabpdf={engine === 'krabpdf' ? '' : undefined}>
                <th scope="row">{data.engines[engine]}<small>{data.versions[engine].replace(/^(Chromium |WeasyPrint version |wkhtmltopdf )/, '')}</small></th>
                {measurement.pdfs_per_second !== undefined ? <>
                  <td>
                    {numbers.format(measurement.pdfs_per_second)}
                    <div className="bench-track" aria-hidden="true"><span data-bench-bar style={{ width: `${100 * measurement.pdfs_per_second / maximum}%` }} /></div>
                  </td>
                  <td>{numbers.format(measurement.p95_ms!)}</td>
                  <td>{numbers.format(measurement.peak_rss_mib!)}</td>
                </> : <td colSpan={3} className="bench-unavailable">
                  {measurement.preflight.passes ? text('Ensayo incompleto', 'Incomplete trial') : text('PDF fuera de los criterios', 'PDF failed validation')}
                </td>}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <div className="benchmark-notes">
        <a href={`#specimen-tab-${document}`}>{text('Ver en el Specimen Book', 'View in the Specimen Book')} <ArrowUpRight size={15} aria-hidden="true" /></a>
        <a href={`${import.meta.env.BASE_URL}specimen-source/${document}.html`}>{text('HTML de la prueba', 'Benchmark HTML')} <ArrowUpRight size={15} aria-hidden="true" /></a>
        <a href={guidePath(locale, 'rendimiento')}>{text('Metodología y datos', 'Method and data')} <ArrowUpRight size={15} aria-hidden="true" /></a>
      </div>
    </div>
  );
}
