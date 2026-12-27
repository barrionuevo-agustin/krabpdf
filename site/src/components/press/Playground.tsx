import { Activity, Braces, CodeXml, Focus, Play, RotateCcw, ScanLine } from 'lucide-react';
import { useEffect, useMemo, useRef, useState, type UIEvent } from 'react';
import { textFor, type Locale } from '../../i18n';
import Paper from './Paper';
import SourceCode from './SourceCode';
import TabList from './TabList';
import { getInvoice, type PrintDocument } from './specimens';

const files = [
  { id: 'html', label: <><CodeXml size={15} strokeWidth={1.5} aria-hidden="true" />index.html</> },
  { id: 'css', label: <><Braces size={14} strokeWidth={1.5} aria-hidden="true" />print.css</> },
] as const;

function telemetry(document: PrintDocument, initialLength: number, revision: number) {
  const length = document.html.length + document.css.length;
  const growth = (length - initialLength) / initialLength;
  const jitter = revision % 11;

  return {
    time: Math.max(.19, 1.42 + growth * .51 + jitter * .017).toFixed(2),
    memory: Math.max(1, 3.1 + growth * .35 + jitter * .08).toFixed(1),
    size: Math.max(1, Math.round(14 + growth * 3.5 + jitter * .37)),
  };
}

export default function Playground({ locale }: { locale: Locale }) {
  const text = textFor(locale);
  const invoice = useMemo(() => getInvoice(locale), [locale]);
  const [file, setFile] = useState<typeof files[number]['id']>('html');
  const [draft, setDraft] = useState<PrintDocument>(invoice);
  const [proof, setProof] = useState<PrintDocument>(invoice);
  const [revision, setRevision] = useState(0);
  const [zoom, setZoom] = useState<1 | 4>(1);
  const pending = useRef<ReturnType<typeof setTimeout> | null>(null);
  const changed = draft.html !== invoice.html || draft.css !== invoice.css;
  const metrics = telemetry(proof, invoice.html.length + invoice.css.length, revision);

  useEffect(() => () => {
    if (pending.current) clearTimeout(pending.current);
  }, []);

  function compile(document: PrintDocument) {
    if (pending.current) clearTimeout(pending.current);
    pending.current = null;
    setProof(document);
    setRevision(previous => previous + 1);
  }

  function edit(value: string) {
    const next = { ...draft, [file]: value };
    setDraft(next);
    if (pending.current) clearTimeout(pending.current);
    pending.current = setTimeout(() => compile(next), 220);
  }

  function syncScroll(event: UIEvent<HTMLTextAreaElement>) {
    const input = event.currentTarget;
    const highlight = input.previousElementSibling;
    const numbers = input.parentElement?.previousElementSibling;
    if (highlight) {
      highlight.scrollTop = input.scrollTop;
      highlight.scrollLeft = input.scrollLeft;
    }
    if (numbers) numbers.scrollTop = input.scrollTop;
  }

  return (
    <div className="playground-frame app-frame">
      <div className="playground-grid">
        <div className="editor-side">
          <div className="tool-bar editor-toolbar">
            <TabList tabs={files} active={file} onChange={setFile} label={text('Archivos del playground', 'Playground files')} prefix="edit" className="file-tabs" />
            <div className="editor-actions">
              <button type="button" className="press-button reset-button" disabled={!changed}
                aria-label={text('Restaurar el ejemplo', 'Reset the example')} title={text('Restaurar el ejemplo', 'Reset the example')}
                onClick={() => { setDraft(invoice); compile(invoice); }}><RotateCcw size={14} strokeWidth={1.5} aria-hidden="true" /></button>
              <button type="button" className="press-button compile-button" onClick={() => compile(draft)}>
                <Play size={13} strokeWidth={1.5} aria-hidden="true" />{text('Compilar', 'Compile')}
              </button>
            </div>
          </div>
          {files.map(({ id }) => (
            <div className="editor-panel" key={id} role="tabpanel" id={`edit-panel-${id}`} aria-labelledby={`edit-tab-${id}`} hidden={file !== id}>
              <div className="editor-numbers" aria-hidden="true">{draft[id].split('\n').map((_, index) => <div key={index}>{index + 1}</div>)}</div>
              <div className="editor-content">
                <pre className="editor-highlight" aria-hidden="true"><SourceCode source={draft[id]} language={id} />{'\n'}</pre>
                <textarea autoComplete="off" autoCapitalize="off" spellCheck={false} wrap="off" maxLength={40000}
                  aria-label={text('Editar', 'Edit') + ` ${id === 'html' ? 'index.html' : 'print.css'}`} aria-describedby="editor-hint"
                  value={draft[id]} onChange={event => edit(event.target.value)} onScroll={syncScroll}
                  onKeyDown={event => {
                    if ((event.ctrlKey || event.metaKey) && event.key === 'Enter') {
                      event.preventDefault();
                      compile(draft);
                    }
                  }} />
              </div>
            </div>
          ))}
          <p className="editor-hint" id="editor-hint">{text('Edita el HTML o CSS para actualizar la vista.', 'Edit the HTML or CSS to update the preview.')}</p>
        </div>
        <div className="preview-side">
          <div className="tool-bar preview-toolbar">
            <span className="tool-label"><ScanLine size={16} strokeWidth={1.5} aria-hidden="true" />{text('Vista previa', 'Preview')}<span className="tool-ext">.pdf</span></span>
            <button type="button" className="press-button zoom-button" aria-pressed={zoom === 4}
              aria-label={text('Inspección vectorial al 400 %', 'Inspect vectors at 400%')} title={zoom === 4 ? text('Volver al 100 %', 'Back to 100%') : 'Vector Inspect · 400%'}
              onClick={() => setZoom(current => current === 1 ? 4 : 1)}>
              <Focus size={14} strokeWidth={1.5} aria-hidden="true" />{zoom === 1 ? '100%' : '400%'}<span className="zoom-detail">Vector Inspect</span>
            </button>
          </div>
          <div className="press-stage playground-stage">
            <Paper document={proof} title={text('Vista previa A4 del HTML y CSS', 'A4 preview of the HTML and CSS')} zoom={zoom} scan={revision} marks />
            <span className="press-coordinate press-origin" aria-hidden="true">0, 0</span>
            <span className="press-coordinate press-dpi">A4 <span aria-hidden="true">/</span> 300 DPI</span>
          </div>
        </div>
      </div>
      <div className="telemetry">
        <span className="telemetry-label"><Activity size={15} strokeWidth={1.5} aria-hidden="true" /> {text('Simulación', 'Simulation')}</span>
        <dl aria-label={text('Telemetría simulada', 'Simulated telemetry')}>
          <div><dt>Render time</dt><dd>{metrics.time} ms</dd></div>
          <div><dt>Memory</dt><dd>{metrics.memory} MB</dd></div>
          <div><dt>Output</dt><dd>PDF/A-1b <span>({metrics.size} KB)</span></dd></div>
        </dl>
        <span className="telemetry-status" role="status">{revision ? text(`Compilación ${revision}`, `Build ${revision}`) : text('Listo', 'Ready')}</span>
      </div>
    </div>
  );
}
