import { motion, useReducedMotion } from 'framer-motion';
import { textFor, type Locale } from '../../i18n';

const benchmarks = [
  { title: { es: 'Arranque en frío', en: 'Cold start' }, rust: 0.8, chrome: 640, unit: 'ms' },
  { title: { es: 'RAM por documento', en: 'RAM per document' }, rust: 4.2, chrome: 185, unit: 'MB' },
  { title: { es: 'Binario / contenedor', en: 'Binary / container' }, rust: 6.5, chrome: 400, unit: 'MB', approximate: true },
] as const;

export default function BenchmarkTable({ locale }: { locale: Locale }) {
  const reduceMotion = useReducedMotion();
  const text = textFor(locale);

  return (
    <table className="bench-table" aria-label={text('Comparativa ilustrativa entre KrabPdf y Puppeteer', 'Illustrative comparison of KrabPdf and Puppeteer')}>
      <thead><tr><th scope="col">{text('Métrica', 'Metric')}</th><th scope="col"><span className="bench-key key-rust" />KrabPdf <span className="bench-engine">/ Rust</span></th><th scope="col"><span className="bench-key key-chrome" />Puppeteer <span className="bench-engine">/ Chromium</span></th></tr></thead>
      <tbody>
        {benchmarks.map(({ title, rust, chrome, unit, ...metric }, index) => (
          <tr key={title.en}>
            <th scope="row">{title[locale]}</th>
            <td>
              <span className="bench-value rust-value">{rust} <small>{unit}</small></span>
              <div className="bench-track" aria-hidden="true"><motion.span className="bar-rust"
                style={{ width: `max(3px, ${rust / chrome * 100}%)` }} initial={false}
                whileInView={reduceMotion ? undefined : { scaleX: [.08, 1] }} viewport={{ once: true }}
                transition={{ duration: .32, delay: index * .06, ease: 'easeOut' }} /></div>
            </td>
            <td>
              <span className="bench-value">{'approximate' in metric ? '~' : ''}{chrome} <small>{unit}</small></span>
              <div className="bench-track" aria-hidden="true"><motion.span className="bar-chrome"
                initial={false} whileInView={reduceMotion ? undefined : { scaleX: [0, 1] }} viewport={{ once: true }}
                transition={{ duration: .75, delay: index * .09, ease: 'easeOut' }} /></div>
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}
