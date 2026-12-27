import { AnimatePresence, motion, useReducedMotion } from 'framer-motion';
import { ArrowUpRight, Award, Barcode, CalendarRange, ChartNoAxesCombined, CodeXml, FileText, Printer, Ruler } from 'lucide-react';
import { useEffect, useMemo, useState } from 'react';
import { textFor, type Locale } from '../../i18n';
import Paper from './Paper';
import SourceCode from './SourceCode';
import TabList from './TabList';
import { getSpecimens } from './specimens';

const icons = {
  factura: FileText,
  informe: ChartNoAxesCombined,
  etiqueta: Barcode,
  ficha: Ruler,
  proyecto: CalendarRange,
  certificado: Award,
};
type SpecimenId = ReturnType<typeof getSpecimens>[number]['id'];

export default function SpecimenBook({ locale }: { locale: Locale }) {
  const [active, setActive] = useState<SpecimenId>('factura');
  const [showSource, setShowSource] = useState(false);
  const reduceMotion = useReducedMotion();
  const text = textFor(locale);
  const specimens = useMemo(() => getSpecimens(locale), [locale]);
  useEffect(() => {
    function activateFromLink() {
      const target = specimens.find(specimen => location.hash === `#specimen-tab-${specimen.id}`);
      if (target) setActive(target.id);
    }
    activateFromLink();
    window.addEventListener('hashchange', activateFromLink);
    return () => window.removeEventListener('hashchange', activateFromLink);
  }, [specimens]);
  const tabs = specimens.map(specimen => {
    const Icon = icons[specimen.id];
    return {
      id: specimen.id,
      label: <><Icon size={20} strokeWidth={1.5} aria-hidden="true" /><span>{specimen.title}</span><ArrowUpRight size={15} strokeWidth={1.5} aria-hidden="true" /></>,
    };
  });

  return (
    <div className="specimen-grid">
      <TabList tabs={tabs} active={active} onChange={setActive} label={text('Plantillas del Specimen Book', 'Specimen Book templates')} prefix="specimen" className="specimen-tabs" vertical />
      {specimens.map(specimen => (
        <div className="specimen-panel" key={specimen.id} role="tabpanel" id={`specimen-panel-${specimen.id}`}
          aria-labelledby={`specimen-tab-${specimen.id}`} hidden={active !== specimen.id}>
          {active === specimen.id && <>
            <div className="tool-bar specimen-toolbar">
              <span className="document-format">{specimen.format}</span>
              <div className="view-toggle" role="group" aria-label={text('Vista de la plantilla', 'Template view')}>
                <button className="press-button" type="button" aria-pressed={!showSource} onClick={() => setShowSource(false)}>
                  <Printer size={15} strokeWidth={1.5} aria-hidden="true" />{text('Vista impresa', 'Print view')}
                </button>
                <button className="press-button" type="button" aria-pressed={showSource} onClick={() => setShowSource(true)}>
                  <CodeXml size={15} strokeWidth={1.5} aria-hidden="true" />{text('Ver código fuente', 'View source')}
                </button>
              </div>
            </div>
            <div className="specimen-display">
              <AnimatePresence initial={false}>
                {showSource ? (
                  <motion.pre className="specimen-source" key="source" tabIndex={0} aria-label={text(`Código fuente de ${specimen.title}`, `Source code for ${specimen.title}`)}
                    initial={reduceMotion ? false : { opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0 }} transition={{ duration: reduceMotion ? 0 : .15 }}>
                    <code><span className="source-caption">print.css</span>{'\n'}<SourceCode source={specimen.document.css} language="css" />
                      {'\n\n'}<span className="source-caption">index.html</span>{'\n'}<SourceCode source={specimen.document.html} language="html" /></code>
                  </motion.pre>
                ) : (
                  <motion.div key="paper" className="press-stage specimen-stage"
                    initial={reduceMotion ? false : { opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0 }} transition={{ duration: reduceMotion ? 0 : .15 }}>
                    <motion.div className="specimen-stack" layout="position"
                      initial={reduceMotion ? false : { rotate: -6, y: -16 }} animate={{ rotate: reduceMotion ? 0 : -2, y: 0 }}
                      transition={{ type: 'spring', stiffness: 250, damping: 23 }}>
                      <Paper document={specimen.document} title={text(`Vista impresa: ${specimen.title}`, `Print view: ${specimen.title}`)} />
                    </motion.div>
                  </motion.div>
                )}
              </AnimatePresence>
            </div>
            <p className="specimen-caption">{specimen.description}</p>
          </>}
        </div>
      ))}
    </div>
  );
}
