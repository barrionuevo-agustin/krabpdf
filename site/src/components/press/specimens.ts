import { textFor, type Locale, type Translate } from '../../i18n';
import { certificate, projectPlan, technicalSheet } from './specimen-documents';

export interface PrintDocument {
  html: string;
  css: string;
  font: 'Source Serif 4' | 'IBM Plex Sans' | 'Barlow Condensed';
  locale: Locale;
}

export interface DocumentTemplate extends Pick<PrintDocument, 'css' | 'font'> {
  html: (text: Translate) => string;
}

const invoice: DocumentTemplate = {
  font: 'Source Serif 4',
  html: text => `<article class="invoice">
  <header class="masthead">
    <span class="brand">ESTUDIO FORMA</span>
    <span>28.05.2025 · AR</span>
  </header>

  <p class="folio">${text('DOCUMENTO / Nº 024', 'DOCUMENT / NO. 024')}</p>
  <h1>${text('Factura', 'Invoice')}</h1>

  <div class="parties">
    <div>
      <small>${text('EMISOR', 'ISSUER')}</small>
      Estudio Forma
    </div>
    <div>
      <small>${text('CLIENTE', 'CLIENT')}</small>
      Editorial Norte
    </div>
  </div>

  <table>
    <thead>
      <tr>
        <th>${text('Concepto', 'Description')}</th>
        <th>${text('Importe', 'Amount')}</th>
      </tr>
    </thead>
    <tbody>
      <tr>
        <td>${text('Dirección de arte', 'Art direction')}</td>
        <td>${text('€ 1.200', '€ 1,200')}</td>
      </tr>
      <tr>
        <td>${text('Diseño editorial', 'Editorial design')}</td>
        <td>€ 840</td>
      </tr>
      <tr>
        <td>${text('Preimpresión', 'Prepress')}</td>
        <td>€ 360</td>
      </tr>
    </tbody>
  </table>

  <div class="total">
    <span>TOTAL EUR</span>
    <strong>${text('€ 2.400', '€ 2,400')}</strong>
  </div>
  <footer>
    <span>ESTUDIO FORMA</span>
    <span>01 / 01</span>
  </footer>
</article>`,
  css: `:root {
  --ink: #141413;
  --accent: #e44d26;
  --serif: 'Source Serif 4', Georgia, serif;
}

@page {
  size: A4;
  margin: 0;
}

.invoice {
  padding: 66px 64px 56px;
  min-height: 297mm;
  display: flex;
  flex-direction: column;
}

.masthead, .parties, .total, footer {
  display: flex;
  justify-content: space-between;
  align-items: baseline;
}

.masthead {
  padding-bottom: 23px;
  border-bottom: 1px solid var(--ink);
  font: 16px var(--mono);
}

.brand {
  font-weight: 700;
}

.brand::before {
  content: '';
  display: inline-block;
  width: 14px;
  height: 14px;
  background: var(--accent);
  margin-right: 12px;
}

.folio {
  color: var(--accent);
  margin: 69px 0 2px;
  font: 17px var(--mono);
}

h1 {
  margin: 0;
  font: 500 104px/.98 var(--serif);
  letter-spacing: -.055em;
}

.parties {
  justify-content: flex-start;
  gap: 104px;
  margin: 57px 0 53px;
  font: 27px/1.25 var(--serif);
}

small {
  display: block;
  margin-bottom: 8px;
  color: #66625d;
  font: 15px var(--mono);
}

table {
  width: 100%;
  border-collapse: collapse;
}

th, td {
  padding: 15px 0;
  border-bottom: 1px solid #b6b0a7;
  text-align: left;
}

th {
  font: 15px var(--mono);
  text-transform: uppercase;
  border-top: 1px solid var(--ink);
  border-bottom-color: var(--ink);
}

td {
  font: 25px/1.2 var(--serif);
}

th:last-child, td:last-child {
  text-align: right;
}

td:last-child {
  font: 21px/1.4 var(--mono);
}

.total {
  margin: 31px 0 52px;
  border-top: 2px solid var(--accent);
  padding-top: 17px;
  font: 16px var(--mono);
}

.total strong {
  color: var(--accent);
  font: 500 43px/1.1 var(--mono);
  letter-spacing: -.045em;
}

footer {
  margin-top: auto;
  padding-top: 15px;
  border-top: 1px solid #b6b0a7;
  color: #66625d;
  font: 14px var(--mono);
}`,
};

const report: DocumentTemplate = {
  font: 'IBM Plex Sans',
  html: text => `<article class="report">
  <header>
    <span>${text('NORTE / FINANZAS', 'NORTE / FINANCE')}</span>
    <span>${text('ABR–JUN · 2025', 'APR–JUN · 2025')}</span>
  </header>

  <p class="kicker">${text('RESULTADOS TRIMESTRALES', 'QUARTERLY RESULTS')}</p>
  <h1>${text('Informe<br>financiero.', 'Financial<br>report.')}</h1>

  <section class="figures">
    <div>
      <small>${text('INGRESOS', 'REVENUE')}</small>
      <strong>${text('€ 128,4k', '€ 128.4k')}</strong>
    </div>
    <div>
      <small>${text('VAR. TRIMESTRAL', 'QUARTERLY CHANGE')}</small>
      <strong>${text('+18,6%', '+18.6%')}</strong>
    </div>
  </section>

  <figure>
    <figcaption>${text('Evolución de ingresos · EUR / miles', 'Revenue trend · EUR thousands')}</figcaption>
    <svg
      viewBox="0 0 630 280"
      role="img"
      aria-label="${text('Ingresos en ascenso de 72 a 128 mil euros', 'Revenue rises from 72 to 128 thousand euros')}"
    >
      <path d="M50 24H616 M50 88H616 M50 152H616 M50 216H616" fill="none" stroke="#b6b0a7" stroke-width="1"/>
      <g fill="#66625d" font-size="15">
        <text x="0" y="30">140</text>
        <text x="0" y="94">110</text>
        <text x="8" y="158">80</text>
        <text x="8" y="222">50</text>
      </g>
      <path d="M70 169L245 153L420 99L595 49V216H70Z" fill="#e44d26" fill-opacity=".11"/>
      <path d="M70 169L245 153L420 99L595 49" fill="none" stroke="#e44d26" stroke-width="4"/>
      <g fill="#e44d26">
        <circle cx="70" cy="169" r="6"/>
        <circle cx="245" cy="153" r="6"/>
        <circle cx="420" cy="99" r="6"/>
        <circle cx="595" cy="49" r="6"/>
      </g>
      <g fill="#141413" font-size="15" text-anchor="middle">
        <text x="70" y="258">MAR</text>
        <text x="245" y="258">${text('ABR', 'APR')}</text>
        <text x="420" y="258">MAY</text>
        <text x="595" y="258">JUN</text>
      </g>
    </svg>
  </figure>

  <footer>
    <span>${text('NORTE / T2 2025', 'NORTE / Q2 2025')}</span>
    <span>01 / 01</span>
  </footer>
</article>`,
  css: `:root {
  --sans: 'IBM Plex Sans', Arial, sans-serif;
}

@page {
  size: A4;
  margin: 0;
}

.report {
  min-height: 297mm;
  padding: 66px 64px 56px;
  display: flex;
  flex-direction: column;
}

header, footer {
  display: flex;
  justify-content: space-between;
  font: 15px var(--mono);
}

header {
  border-bottom: 1px solid #141413;
  padding-bottom: 23px;
}

.kicker {
  margin: 56px 0 8px;
  color: #e44d26;
  font: 17px var(--mono);
}

h1 {
  font: 600 104px/.91 var(--sans);
  letter-spacing: -.055em;
  margin: 0 0 46px;
}

.figures {
  display: grid;
  grid-template-columns: 1fr 1fr;
  border-block: 1px solid #141413;
  padding: 18px 0;
}

.figures div + div {
  border-left: 1px solid #b6b0a7;
  padding-left: 25px;
}

small {
  display: block;
  font: 15px var(--mono);
}

strong {
  display: block;
  margin-top: 8px;
  font: 500 46px/1.05 var(--mono);
  letter-spacing: -.045em;
}

.figures div + div strong {
  color: #e44d26;
}

figure {
  margin: 34px 0 0;
}

figcaption {
  margin-bottom: 14px;
  font: 500 20px var(--sans);
}

svg {
  width: 100%;
  font-family: var(--mono);
}

footer {
  margin-top: auto;
  border-top: 1px solid #b6b0a7;
  padding-top: 15px;
  color: #66625d;
}`,
};

const tracking = 'FM0248';
const code39: Record<string, string> = {
  '*': 'nwnnwnwnn', F: 'nnwnwwnnn', M: 'wnwnnnnwn',
  '0': 'nnnwwnwnn', '2': 'nnwwnnnnw', '4': 'nnnwwnnnw', '8': 'wnnwnnwnn',
};

function barcode(text: string, label: string) {
  let x = 10;
  const bars = Array.from(`*${text}*`, char => {
    const strokes = Array.from(code39[char], (element, index) => {
      const width = element === 'w' ? 3 : 1;
      const stroke = index % 2 === 0 ? `<rect x="${x}" width="${width}" height="30"/>` : '';
      x += width;
      return stroke;
    });
    x += 1;
    return strokes.filter(Boolean).join('');
  });

  return `<svg viewBox="0 0 ${x + 9} 30" role="img" aria-label="${label} ${text}">
        ${bars.join('\n        ')}
      </svg>`;
}

const logistics: DocumentTemplate = {
  font: 'Barlow Condensed',
  html: text => `<article class="dispatch">
  <header>
    <span>${text('FORMA / LOGÍSTICA', 'FORMA / LOGISTICS')}</span>
    <span>${text('ETIQUETA', 'LABEL')} 100 × 150 MM</span>
  </header>

  <section class="label">
    <div class="route">
      <span>${text('ENVÍO TERRESTRE', 'GROUND SHIPPING')}</span>
      <strong>AR</strong>
    </div>

    <p class="kicker">${text('RUTA', 'ROUTE')} / 028</p>
    <h1>Rosario.</h1>

    <div class="address">
      <small>${text('DESTINATARIO', 'RECIPIENT')}</small>
      Editorial Norte<br>San Lorenzo 248<br>S2000 · Santa Fe
    </div>
    <div class="tracking">
      ${barcode(tracking, text('Código de barras', 'Barcode'))}
      <span>${tracking}</span>
    </div>
    <div class="label-end">
      <span>${text('2,40 KG', '2.40 KG')}</span>
      <span>${text('BULTO', 'PARCEL')} 01 / 01</span>
    </div>
  </section>

  <footer>
    <span>${text('PÁGINA A4', 'A4 PAGE')}</span>
    <span>01 / 01</span>
  </footer>
</article>`,
  css: `:root {
  --display: 'Barlow Condensed', 'Arial Narrow', sans-serif;
}

@page {
  size: A4;
  margin: 0;
}

.dispatch {
  min-height: 297mm;
  padding: 66px 64px 56px;
  display: flex;
  flex-direction: column;
}

header, footer, .label-end {
  display: flex;
  justify-content: space-between;
  font: 15px var(--mono);
}

header {
  border-bottom: 1px solid #141413;
  padding-bottom: 23px;
}

.label {
  width: 100mm;
  height: 150mm;
  margin: auto;
  border: 2px solid #141413;
  display: flex;
  flex-direction: column;
  position: relative;
}

.route {
  background: #141413;
  color: #f7f5f0;
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 13px 18px;
  font: 13px var(--mono);
}

.route span {
  font: 600 22px/1 var(--display);
  letter-spacing: .045em;
}

.route strong {
  font-size: 24px;
  color: #f7f5f0;
}

.kicker {
  margin: 25px 20px 2px;
  font: 15px var(--mono);
  color: #e44d26;
}

h1 {
  margin: 0 20px;
  font: 600 88px/.93 var(--display);
  letter-spacing: -.025em;
}

.address {
  border-top: 1px solid #141413;
  margin: 25px 20px;
  padding-top: 15px;
  font: 17px/1.35 var(--mono);
}

small {
  display: block;
  font: 12px var(--mono);
  margin-bottom: 8px;
}

.tracking {
  margin: auto 20px 15px;
  text-align: center;
  font: 14px var(--mono);
  letter-spacing: .35em;
}

.tracking svg {
  width: 100%;
  height: auto;
  display: block;
  margin-bottom: 7px;
  fill: #141413;
}

.label-end {
  border-top: 1px solid #141413;
  padding: 13px 18px;
  font-size: 12px;
}

footer {
  border-top: 1px solid #b6b0a7;
  padding-top: 15px;
  color: #66625d;
}`,
};

const specimens = [
  { id: 'factura', englishFilename: 'invoice', title: { es: 'Factura editorial', en: 'Editorial invoice' }, description: { es: 'Tipografía editorial, importes alineados y separadores de tinta fina.', en: 'Editorial typography, aligned amounts, and fine rules.' }, document: invoice },
  { id: 'informe', englishFilename: 'financial-report', title: { es: 'Reporte financiero', en: 'Financial report' }, description: { es: 'Indicadores trimestrales con un gráfico SVG vectorial.', en: 'Quarterly metrics and a vector SVG chart.' }, document: report },
  { id: 'etiqueta', englishFilename: 'shipping-label', title: { es: 'Etiqueta logística', en: 'Shipping label' }, description: { es: 'Etiqueta de 100 × 150 mm con código de barras Code 39 en SVG.', en: 'A 100 × 150 mm label with a Code 39 barcode in SVG.' }, document: logistics, format: 'A4 · 100 × 150 mm' },
  { id: 'ficha', englishFilename: 'technical-datasheet', title: { es: 'Ficha técnica', en: 'Technical datasheet' }, description: { es: 'Plano vectorial con cotas, material y tolerancia de fabricación.', en: 'A vector drawing with dimensions, material, and manufacturing tolerance.' }, document: technicalSheet },
  { id: 'proyecto', englishFilename: 'project-plan', title: { es: 'Plan de proyecto', en: 'Project plan' }, description: { es: 'Cronograma de cuatro semanas desde el concepto hasta la preimpresión.', en: 'A four-week schedule from concept through prepress.' }, document: projectPlan },
  { id: 'certificado', englishFilename: 'certificate', title: { es: 'Certificado', en: 'Certificate' }, description: { es: 'Constancia de participación con sello, folio y fecha de emisión.', en: 'A certificate of participation with a seal, reference number, and issue date.' }, document: certificate },
] as const;

export const specimenCount = specimens.length;

function printDocument({ html, css, font }: DocumentTemplate, locale: Locale): PrintDocument {
  return { html: html(textFor(locale)), css, font, locale };
}

export function getSpecimens(locale: Locale) {
  const base = import.meta.env.BASE_URL;
  return specimens.map(specimen => {
    const filename = locale === 'en' ? specimen.englishFilename : specimen.id;
    const path = locale === 'en' ? `en/${filename}` : filename;
    return {
      id: specimen.id,
      filename,
      title: specimen.title[locale],
      description: specimen.description[locale],
      format: 'format' in specimen ? specimen.format : textFor(locale)('A4 · 01 página', 'A4 · 01 page'),
      document: printDocument(specimen.document, locale),
      pdf: `${base}specimen-pdfs/${path}.pdf`,
      preview: `${base}specimen-previews/${path}.webp`,
      source: `${base}specimen-source/${path}.html`,
    };
  });
}
