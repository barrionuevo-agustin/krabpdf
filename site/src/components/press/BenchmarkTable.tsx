import { useState } from 'react';
import { ArrowUpRight } from 'lucide-react';
import { guidePath, textFor, type Locale } from '../../i18n';

type Mode = 'cold' | 'resident';
type Measurement = {
  pdfs_per_second: number;
  p95_ms: number;
  peak_rss_mib: number;
  version?: string;
};
type Metric = Exclude<keyof Measurement, 'version'>;
type SpecimenResults<T> = Record<string, Record<string, T>>;
type EngineResults<T> = Record<string, SpecimenResults<T>>;
type BenchmarkReport<T = Measurement> = {
  documents: Record<string, Record<Locale, string>>;
  engines: Record<string, string>;
  versions: Record<string, string>;
  results: Record<Mode, EngineResults<T>>;
};
type TrialMeasurement = Partial<Measurement> & { preflight: { passes: boolean } };
type BenchmarkSource = BenchmarkReport<TrialMeasurement> & {
  concurrency: number[];
  reruns?: Record<string, { versions: Record<string, string> }>;
};

function displayVersion(version: string): string {
  return /^[a-f0-9]{40}$/.test(version) ? version.slice(0, 7)
    : version.replace(/^(Chromium |WeasyPrint version |sghtmltopdf |pdfpecker )/i, '');
}

export function publishBenchmark(report: BenchmarkSource): BenchmarkReport {
  const results: BenchmarkReport['results'] = { cold: {}, resident: {} };
  const engines: BenchmarkReport['engines'] = {};
  const versions: BenchmarkReport['versions'] = {};
  const specimenIds = Object.keys(report.documents);

  for (const mode of ['cold', 'resident'] as const) {
    for (const [engine, documents] of Object.entries(report.results[mode])) {
      const measurements: SpecimenResults<Measurement> = {};
      const version = report.versions[engine];
      for (const [document, trials] of Object.entries(documents)) {
        const byConcurrency: Record<string, Measurement> = {};
        const rerunVersion = report.reruns?.[document]?.versions[engine];
        for (const [workers, entry] of Object.entries(trials)) {
          if (!entry.preflight.passes) continue;
          const { pdfs_per_second, p95_ms, peak_rss_mib } = entry;
          if (pdfs_per_second === undefined || p95_ms === undefined || peak_rss_mib === undefined) continue;
          byConcurrency[workers] = { pdfs_per_second, p95_ms, peak_rss_mib };
          if (rerunVersion && rerunVersion !== version) {
            byConcurrency[workers].version = displayVersion(rerunVersion);
          }
        }
        if (Object.keys(byConcurrency).length > 0) measurements[document] = byConcurrency;
      }
      if (Object.keys(measurements).length === 0) continue;
      const passedSuite = specimenIds.every(document =>
        report.concurrency.every(workers => measurements[document]?.[workers] !== undefined));
      if (engine !== 'krabpdf' && !passedSuite) continue;
      results[mode][engine] = measurements;
      engines[engine] = report.engines[engine];
      versions[engine] = displayVersion(version);
    }
  }

  return { documents: report.documents, engines, versions, results };
}

export default function BenchmarkTable({ data, locale }: { data: BenchmarkReport; locale: Locale }) {
  const text = textFor(locale);
  const [document, setDocument] = useState('factura');
  const [mode, setMode] = useState<Mode>('resident');
  const [workers, setWorkers] = useState('4');
  const [metric, setMetric] = useState<Metric>('pdfs_per_second');
  const metrics = [
    { key: 'pdfs_per_second', label: 'PDF/s', unit: '' },
    { key: 'p95_ms', label: 'p95', unit: 'ms' },
    { key: 'peak_rss_mib', label: text('RAM pico', 'Peak RAM'), unit: 'MiB' },
  ] as const;
  const numbers = new Intl.NumberFormat(locale, { maximumFractionDigits: 2 });
  const descending = metric === 'pdfs_per_second';
  const rows = Object.entries(data.results[mode]).flatMap(([engine, documents]) => {
    const measurement = documents[document]?.[workers];
    return measurement ? [{ engine, measurement }] : [];
  }).sort((a, b) => descending ? b.measurement[metric] - a.measurement[metric] : a.measurement[metric] - b.measurement[metric]);
  const maximum = Math.max(1, ...rows.map(({ measurement }) => measurement[metric]));

  return (
    <div className="bench-layout">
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
      <div className="bench-results">
        <div className="bench-selection">
          <div className="bench-metrics" role="group" aria-label={text('Ordenar y graficar por métrica', 'Sort and chart by metric')}>
            {metrics.map(({ key, label }) => (
              <button key={key} type="button" aria-pressed={metric === key} onClick={() => setMetric(key)}>{label}</button>
            ))}
          </div>
        </div>
        <div className="bench-overflow" tabIndex={0} role="region" aria-label={text('Resultados del benchmark', 'Benchmark results')}>
          <table className="bench-table" aria-label={data.documents[document][locale]}>
            <thead><tr>
              <th scope="col">{text('Motor', 'Engine')}</th>
              {metrics.map(({ key, label, unit }) => (
                <th scope="col" key={key} aria-sort={metric === key ? descending ? 'descending' : 'ascending' : undefined}>
                  {label} {unit && <small>{unit}</small>}
                </th>
              ))}
            </tr></thead>
            <tbody>
              {rows.map(({ engine, measurement }) => (
                <tr key={engine} data-krabpdf={engine === 'krabpdf' ? '' : undefined}>
                  <th scope="row">{data.engines[engine]}<small>{measurement.version ?? data.versions[engine]}</small></th>
                  {metrics.map(({ key }) => (
                    <td key={key} data-chart={metric === key ? '' : undefined}>
                      <div className="bench-figure">
                        <span>{numbers.format(measurement[key])}</span>
                        <div className="bench-track" aria-hidden="true"><span style={{ width: metric === key ? `${100 * measurement[key] / maximum}%` : '0%' }} /></div>
                      </div>
                    </td>
                  ))}
                </tr>
              ))}
              {rows.length === 0 && <tr><td colSpan={4} className="bench-unavailable">
                {text('Sin resultados validados para esta selección.', 'No validated results for this selection.')}
              </td></tr>}
            </tbody>
          </table>
        </div>
        <div className="benchmark-notes">
          <a href={guidePath(locale, 'rendimiento')}>{text('Metodología y datos', 'Method and data')} <ArrowUpRight size={15} aria-hidden="true" /></a>
          <a href={`#specimen-tab-${document}`}>{text('Ver en el Specimen Book', 'View in the Specimen Book')} <ArrowUpRight size={15} aria-hidden="true" /></a>
          <a href={`${import.meta.env.BASE_URL}specimen-source/${document}.html`}>{text('HTML de la prueba', 'Benchmark HTML')} <ArrowUpRight size={15} aria-hidden="true" /></a>
        </div>
      </div>
    </div>
  );
}
